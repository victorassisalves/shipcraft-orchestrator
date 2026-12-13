use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Temp {
    root: PathBuf,
}
impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item003-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary project");
    }
}
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{ItemError, ItemSource, ItemSpec, Lane};
const ITEM1: &str = include_str!("fixtures/item-001-state-machine.md");
const ITEM2: &str = include_str!("fixtures/item-002-rounds-and-sha.md");
const PATH2: &str = "docs/items/item-002-rounds-and-sha.md";
fn live(temp: &Temp) -> ItemFiles {
    temp.write("docs/items/item-001-state-machine.md", ITEM1);
    temp.write(PATH2, ITEM2);
    ItemFiles::new(&temp.root)
}
fn loaded(result: Result<ItemSpec, ItemError>) -> ItemSpec {
    assert!(result.is_ok(), "{result:?}");
    result.unwrap()
}
fn unreadable(result: Result<ItemSpec, ItemError>, path: &str) {
    assert!(
        matches!(&result, Err(ItemError::Unreadable { path: got, detail }) if got == path && !detail.is_empty()),
        "{result:?}"
    );
}

#[test] // AC 17: live item 001 is a second default-behavior control.
fn live_items_supply_title_default_lane_and_only_the_interface_section() {
    let temp = Temp::new("live-items");
    let files = live(&temp);
    let item = loaded(files.load("002"));
    assert_eq!(item.id(), "002");
    assert_eq!(
        item.title(),
        "CI and review rounds, tied to the commit SHA (0.1 Pilot)"
    );
    assert_eq!(item.lane(), Lane::Behavior);
    assert!(item.interface().is_some());
    let interface = item.interface().unwrap();
    assert!(interface.contains("pub fn tracked(lane: Lane, caps: Caps) -> Item;"));
    assert!(!interface.contains("## Frozen interface"));
    assert!(!interface.contains("## Acceptance criteria"));
    assert_eq!(interface, interface.trim());
    let first = loaded(files.load("001"));
    assert_eq!(first.id(), "001");
    assert_eq!(
        first.title(),
        "item state machine, the straight path (0.1 Pilot)"
    );
    assert_eq!(first.lane(), Lane::Behavior);
    assert!(
        first
            .interface()
            .unwrap()
            .contains("pub fn apply(&mut self, fact: Fact) -> Outcome;")
    );
}
#[test] // AC 18
fn id_relative_path_and_absolute_path_load_the_same_item() {
    let temp = Temp::new("item-paths");
    let files = live(&temp);
    let by_id = loaded(files.load("002"));
    assert_eq!(loaded(files.load(PATH2)), by_id);
    assert_eq!(
        loaded(files.load(temp.root.join(PATH2).to_str().unwrap())),
        by_id
    );
}
#[test] // AC 19
fn missing_id_unpadded_id_and_missing_paths_are_not_found() {
    let temp = Temp::new("missing-items");
    let files = live(&temp);
    for item in ["004", "2", "docs/items/missing.md", "missing.md"] {
        assert_eq!(
            files.load(item),
            Err(ItemError::NotFound { item: item.into() })
        );
    }
    let absolute = temp.root.join("absent.md");
    let item = absolute.to_str().unwrap();
    assert_eq!(
        files.load(item),
        Err(ItemError::NotFound { item: item.into() })
    );
}
#[test] // AC 19 boundary: creation order differs from sorted order.
fn ambiguous_id_lists_sorted_project_relative_paths() {
    let temp = Temp::new("ambiguous-items");
    temp.write("docs/items/item-005-b.md", "# Item 005: B\n");
    temp.write("docs/items/item-005-a.md", "# Item 005: A\n");
    temp.write("docs/items/item-0050-extra.md", "# Extra\n");
    assert_eq!(
        ItemFiles::new(&temp.root).load("005"),
        Err(ItemError::Ambiguous {
            item: "005".into(),
            paths: vec![
                "docs/items/item-005-a.md".into(),
                "docs/items/item-005-b.md".into()
            ]
        })
    );
}
#[test] // AC 20
fn lane_is_case_insensitive_and_defaults_to_behavior() {
    let temp = Temp::new("item-lanes");
    let files = ItemFiles::new(&temp.root);
    for (text, lane) in [
        ("# Title\nLane: mechanical\n## Body\n", Lane::Mechanical),
        ("# Title\nLane: Mechanical\n## Body\n", Lane::Mechanical),
        ("# Title\nLane: BeHaViOr\n", Lane::Behavior),
        ("# Title\n## Body\n", Lane::Behavior),
    ] {
        temp.write("note.md", text);
        assert_eq!(loaded(files.load("note.md")).lane(), lane);
    }
}
#[test] // AC 20 boundary: late invalid lane also cannot override the header.
fn late_lane_is_ignored_but_invalid_header_lane_is_unreadable() {
    let temp = Temp::new("late-lanes");
    let files = ItemFiles::new(&temp.root);
    for late in ["mechanical", "fast"] {
        temp.write("note.md", &format!("# Title\n## Body\nLane: {late}\n"));
        assert_eq!(loaded(files.load("note.md")).lane(), Lane::Behavior);
    }
    temp.write("note.md", "# Title\nLane: fast\n## Body\n");
    unreadable(files.load("note.md"), "note.md");
    let absolute = temp.root.join("note.md");
    unreadable(
        files.load(absolute.to_str().unwrap()),
        absolute.to_str().unwrap(),
    );
}
#[test] // AC 21: closing heading inside a fence must not truncate the interface.
fn interface_heading_suffix_and_fenced_headings_are_preserved() {
    let temp = Temp::new("fenced-interface");
    temp.write("docs/items/item-006-fence.md", "# Item 006: Fence\n## Frozen interface (crate example)\n\n```rust\n## not a section\nfn run();\n```\n\n## Acceptance criteria\nnot interface\n");
    let item = loaded(ItemFiles::new(&temp.root).load("006"));
    assert_eq!(
        item.interface(),
        Some("```rust\n## not a section\nfn run();\n```")
    );
    temp.write("empty.md", "# Empty\n## Frozen interface\n \n\t\n## Next\n");
    let empty = loaded(ItemFiles::new(&temp.root).load("empty.md"));
    // Absent and blank both refuse in core; the adapter keeps a present blank section.
    assert_eq!(empty.interface(), Some(""));
}
#[test] // AC 21: literal first '# ' title, stem fallback ids, missing title error.
fn absent_interface_title_rules_and_filename_fallback_are_explicit() {
    let temp = Temp::new("item-titles");
    let files = ItemFiles::new(&temp.root);
    temp.write("notes.md", "# A whole title\n## Body\n");
    let item = loaded(files.load("notes.md"));
    assert_eq!(item.id(), "notes");
    assert_eq!(item.title(), "A whole title");
    assert_eq!(item.interface(), None);
    temp.write("item-solo.md", "# Another title\n");
    assert_eq!(loaded(files.load("item-solo.md")).id(), "item-solo");
    temp.write(
        "fenced.md",
        "```text\n# First even inside fence\n```\n# Later title\n",
    );
    assert_eq!(
        loaded(files.load("fenced.md")).title(),
        "First even inside fence"
    );
    temp.write("untitled.md", "## Body\nNo title\n");
    unreadable(files.load("untitled.md"), "untitled.md");
}
