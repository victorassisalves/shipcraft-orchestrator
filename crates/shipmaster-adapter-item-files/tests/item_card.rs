include!("../../shipmaster-cli/tests/fixtures/me.rs");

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
            "item023-{name}-{}-{stamp}-{}",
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

use DiscoveryGap::*;
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{Areas, DiscoveryGap, ItemSource, ItemTexts};
const P: &str = "docs/items/item-900-t.md";
const E: &str = concat!(
    "# Item 900: t\n\nArea: cli\n\n## Discovery card\n\n- Problem:\n  - The queue starts an item without a card.\n- Success signal, with fakes:\n  - `",
    me!(),
    " queue --once` starts only the item with a card.\n\n## Acceptance criteria (countable)\n\n### The planner\n1. A gated item without a card waits.\n9b. A boundary.\n"
);
const PROBLEM: &str = "- Problem:\n  - The queue starts an item without a card.\n";
const SIGNAL: &str = concat!(
    "- Success signal, with fakes:\n  - `",
    me!(),
    " queue --once` starts only the item with a card.\n"
);
fn ordinary() -> Vec<String> {
    vec![
        E.into(),
        E.replacen(
            PROBLEM,
            "- Problem 1 (the main one). The queue starts it.\n",
            1,
        )
        .replacen(
            SIGNAL,
            concat!("- Success signal: ", me!(), " starts only it.\n"),
            1,
        ),
    ]
}
fn near_misses() -> Vec<(String, Vec<DiscoveryGap>, u32)> {
    vec![
        (E.replacen("## Discovery card\n", "", 1), vec![Section], 2),
        (
            E.replacen("## Discovery card\n", "## Discovery cards\n", 1),
            vec![Section],
            2,
        ),
        (E.replacen(PROBLEM, "- Problem:\n", 1), vec![Problem], 2),
        (E.replacen("- Problem:", "- Problems:", 1), vec![Problem], 2),
        (
            E.replacen("- Problem:\n", "- Problem:\n\n", 1),
            vec![Problem],
            2,
        ),
        (E.replacen(SIGNAL, "", 1), vec![Signal], 2),
        (
            E.replacen("## Acceptance criteria (countable)\n", "", 1),
            vec![Criteria],
            0,
        ),
        (
            E.replacen(
                "## Acceptance criteria (countable)",
                "## Acceptance criteriaX",
                1,
            ),
            vec![Criteria],
            0,
        ),
        (
            E.replacen(
                "1. A gated item without a card waits.\n9b. A boundary.\n",
                "1.no space\n- 1. x\n  2. x\n",
                1,
            ),
            vec![Criteria],
            0,
        ),
        (
            E.replacen("## Discovery card\n", "## Discovery card   \n", 1),
            vec![],
            2,
        ),
    ]
}
fn fences() -> Vec<(String, Vec<DiscoveryGap>, u32)> {
    vec![
        (
            E.replacen("## Discovery card\n", "```\n## Discovery card\n```\n", 1),
            vec![Section],
            2,
        ),
        (
            E.replacen(
                "- Success signal, with fakes:",
                "~~~text\n## Other\n~~~\n- Success signal, with fakes:",
                1,
            ),
            vec![],
            2,
        ),
        (
            E.replacen("9b. A boundary.\n", "~~~\n2. b\n~~~\n", 1),
            vec![],
            1,
        ),
        (
            E.replacen(
                PROBLEM,
                "- Problem:\n  ~~~\n  code\n  ~~~\n  - after the fence\n",
                1,
            ),
            vec![Problem],
            2,
        ),
        (
            E.replacen(
                "### The planner\n1. A gated item without a card waits.\n",
                "### A\n1. a\n### B\n1. b\n",
                1,
            ),
            vec![],
            3,
        ),
        (E.replacen("9b. A boundary.", "10ab. x", 1), vec![], 1),
    ]
}
fn check(text: &str, gaps: &[DiscoveryGap], n: u32) {
    let t = Temp::new("052-card");
    t.write(P, text);
    let s = ItemFiles::new(&t.root).load("900").unwrap();
    assert_eq!(s.card().gaps(), gaps, "{text}");
    assert_eq!(s.card().criteria(), n, "{text}");
    assert_eq!(s.card().complete(), gaps.is_empty());
}
#[test] // 3
fn ordinary_and_inline_bullets() {
    for text in ordinary() {
        check(&text, &[], 2);
    }
}
#[test] // 4
fn near_miss_headings_bullets_and_numbering() {
    for (text, gaps, n) in near_misses() {
        check(&text, &gaps, n);
    }
}
#[test] // 5
fn fences_and_restarted_numbering() {
    for (text, gaps, n) in fences() {
        check(&text, &gaps, n);
    }
}
#[test] // 6
fn card_never_refuses_and_text_loader_agrees() {
    let t = Temp::new("052-loaders");
    for (text, gaps, areas) in [
        (
            "# Item 901: w\n\nArea: a\n",
            vec![Section, Criteria],
            Areas::named(&["a"]),
        ),
        (
            "# Item 901: w\n\n## Discovery card\n",
            vec![Problem, Signal, Criteria],
            Areas::whole(),
        ),
    ] {
        t.write("docs/items/item-901-w.md", text);
        let s = ItemFiles::new(&t.root).load("901").unwrap();
        assert_eq!(s.areas(), &areas);
        assert_eq!(s.card().gaps(), gaps);
    }
    let texts = ItemFiles::new(Path::new("/nonexistent-052"));
    for text in ordinary()
        .into_iter()
        .chain(near_misses().into_iter().map(|x| x.0))
        .chain(fences().into_iter().map(|x| x.0))
    {
        t.write(P, &text);
        let s = ItemFiles::new(&t.root).load("900").unwrap();
        assert_eq!(texts.load_text(P, &text).unwrap().card(), s.card());
    }
}
#[test] // 7
fn repository_items_keep_loading_with_cards() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let items = ItemFiles::new(&root);
    let mut count = 0;
    let mut found = false;
    for entry in fs::read_dir(root.join("docs/items")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap();
        let id = name
            .strip_prefix("item-")
            .unwrap()
            .split('-')
            .next()
            .unwrap();
        let s = items.load(id).unwrap();
        count += 1;
        if ["011", "014"].contains(&id) {
            assert_eq!(s.card().gaps(), [Section, Criteria], "{name}");
        } else if id.parse::<u32>().unwrap() <= 50 {
            assert!(s.card().complete(), "{name}: {:?}", s.card());
        }
        if id == "052" {
            found = true;
            assert!(s.card().complete());
            assert!(s.card().criteria() >= 15);
            assert_eq!(
                s.areas(),
                &Areas::named(&["card", "cli", "item-files", "queue", "status"])
            );
        }
    }
    assert!(found);
    assert!(count >= 48, "read {count} files");
}
