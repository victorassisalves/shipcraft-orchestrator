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
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{Areas, ItemError, ItemSource, ItemSpec, Lane};

fn load(temp: &Temp, text: &str) -> Result<ItemSpec, ItemError> {
    temp.write("note.md", text);
    ItemFiles::new(&temp.root).load("note.md")
}
fn names(temp: &Temp, text: &str) -> Vec<String> {
    load(temp, text).unwrap().areas().names().to_vec()
}
fn whole(temp: &Temp, text: &str) {
    assert_eq!(
        load(temp, text).unwrap().areas(),
        &Areas::whole(),
        "{text:?}"
    );
}
fn bad(temp: &Temp, text: &str, detail: &str) {
    assert_eq!(
        load(temp, text),
        Err(ItemError::Unreadable {
            path: "note.md".into(),
            detail: detail.into(),
        }),
        "{text:?}"
    );
}
fn n(name: &str, line: usize) -> String {
    format!(
        "line {line}: area `{name}` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit"
    )
}
fn second(line: usize, first: usize) -> String {
    format!("line {line}: a second `Area:` line (the first is line {first})")
}

#[test] // AC 2
fn ordinary_areas_load_by_id_relative_and_absolute_path() {
    let temp = Temp::new("load-forms");
    let path = "docs/items/item-900-t.md";
    let absolute = temp.write(path, "# Item 900: T\nArea: journal, cli\n## Body\n");
    let files = ItemFiles::new(&temp.root);
    let item = files.load("900").unwrap();
    assert_eq!(item.areas().names(), ["cli", "journal"]);
    assert_eq!(item.title(), "T");
    assert_eq!(item.lane(), Lane::Behavior);
    assert_eq!(item.interface(), None);
    assert_eq!(files.load(path).unwrap(), item);
    assert_eq!(files.load(absolute.to_str().unwrap()).unwrap(), item);
}

#[test] // AC 3
fn names_are_trimmed_ascii_lowercased_deduplicated_and_sorted() {
    let temp = Temp::new("normalization");
    for (text, expected) in [
        (
            "# T\nArea:  Journal ,CLI,journal , cli\t\n",
            vec!["cli", "journal"],
        ),
        ("# T\nArea:x\n", vec!["x"]),
        ("# T\nArea: a,,b,\n", vec!["a", "b"]),
        (
            "# T\nArea: q_1, 2-b, Item-Files\n",
            vec!["2-b", "item-files", "q_1"],
        ),
        ("# T\r\nArea: B, a\r\n## Body\r\n", vec!["a", "b"]),
        ("# T\nArea: \u{2003}A\u{2003}, b\n", vec!["a", "b"]),
    ] {
        assert_eq!(names(&temp, text), expected, "{text:?}");
    }
    let longest = "a".repeat(40);
    assert_eq!(names(&temp, &format!("# T\nArea: {longest}\n")), [longest]);
}

#[test] // AC 4
fn missing_empty_and_star_values_hold_the_whole_project() {
    let temp = Temp::new("whole");
    for text in [
        "# T\n## Body\n",
        "# T\nLane: mechanical\n## Body\n",
        "# T\nArea:\n",
        "# T\nArea:   \n",
        "# T\nArea: ,\n",
        "# T\nArea: , ,\n",
        "# T\nArea: *\n",
        "# T\nArea: a, *\n",
        "# T\nArea: A , * , b\n",
    ] {
        whole(&temp, text);
    }
    assert_eq!(names(&temp, "# T\nArea: a\n"), ["a"]);
}

#[test] // AC 5a
fn header_area_can_precede_title_or_lane_and_skips_one_leading_bom() {
    let temp = Temp::new("header");
    for (text, lane) in [
        ("Area: x\n# T\n## Body\n", Lane::Behavior),
        ("# T\nLane: mechanical\nArea: x\n", Lane::Mechanical),
        (
            "# T\nArea: x\nLane: mechanical\n## Body\n",
            Lane::Mechanical,
        ),
        ("# T\nArea: x\n", Lane::Behavior),
        ("\u{FEFF}Area: x\n# T\n", Lane::Behavior),
    ] {
        let item = load(&temp, text).unwrap();
        assert_eq!(item.areas().names(), ["x"], "{text:?}");
        assert_eq!(item.title(), "T");
        assert_eq!(item.lane(), lane);
    }
}

#[test] // AC 5b
fn body_area_lines_are_ignored_even_when_duplicate_or_invalid() {
    let temp = Temp::new("body");
    whole(&temp, "# T\n## Body\nArea: x\n");
    assert_eq!(
        names(&temp, "# T\nArea: a\n## Body\nArea: b\nArea: bad name\n"),
        ["a"]
    );
    whole(&temp, "# T\n## Body\nArea: a\nArea: b\n");
}

#[test] // AC 6
fn fenced_areas_and_headings_do_not_participate_in_header_parsing() {
    let temp = Temp::new("fences");
    assert_eq!(
        names(&temp, "# T\n```text\nArea: x\n```\nArea: y\n## Body\n"),
        ["y"]
    );
    whole(&temp, "# T\n~~~\nArea: bad name\nArea: z\n~~~\n## Body\n");
    assert_eq!(
        names(&temp, "# T\n```\n## not a heading\n```\nArea: x\n## Body\n"),
        ["x"]
    );
    // The existing Fences rules include longer, indented and mixed fence runs.
    for (open, close) in [("   ````text", "   ````"), ("~~~~text", "~~~~")] {
        let text = format!("# T\n{open}\n```\nArea: bad name\n## example\n```\n{close}\nArea: y\n");
        assert_eq!(names(&temp, &text), ["y"]);
    }
}

#[test] // AC 7
fn only_the_exact_unindented_area_key_counts() {
    let temp = Temp::new("keys");
    for line in [
        "area: x",
        "AREA: x",
        "Area : x",
        "Areas: x",
        " Area: x",
        "- Area: x",
        "> Area: x",
    ] {
        let text = format!("# T\n{line}\n");
        whole(&temp, &text);
        assert_eq!(names(&temp, &format!("{text}Area: y\n")), ["y"], "{line}");
    }
}

#[test] // AC 8a
fn invalid_names_report_the_first_trimmed_original_name_with_escapes() {
    let temp = Temp::new("invalid-names");
    let too_long = "a".repeat(41);
    for (value, shown) in [
        ("item files", "item files"),
        ("a/b", "a/b"),
        ("a.b", "a.b"),
        ("x, Item Files", "Item Files"),
        ("é", "é"),
        ("**", "**"),
        ("a*", "a*"),
        ("*x", "*x"),
        ("ok, a b, c d", "a b"),
        ("*, Bad Name", "Bad Name"),
        ("a, *, x.y", "x.y"),
        ("a;b", "a;b"),
        ("..", ".."),
        ("../x", "../x"),
        ("\u{212A}", "\u{212A}"),
        ("-x", "-x"),
        ("_", "_"),
        ("-", "-"),
        (too_long.as_str(), too_long.as_str()),
        ("a\u{1b}b", "a\\u{1b}b"),
        ("x\u{200B}", "x\\u{200b}"),
        ("`journal`", "`journal`"),
        ("  Item Files\t", "Item Files"),
        ("a'b", "a\\'b"),
        ("a\"b", "a\\\"b"),
        ("a\\b", "a\\\\b"),
    ] {
        bad(&temp, &format!("# T\nArea: {value}\n"), &n(shown, 2));
    }
}

#[test] // AC 8b
fn area_errors_keep_physical_line_numbers_shown_paths_and_existing_error_priority() {
    let temp = Temp::new("error-context");
    bad(&temp, "# T\nLane: behavior\n\nArea: a b\n", &n("a b", 4));
    bad(&temp, "# T\n```\nx\n```\nArea: a b\n", &n("a b", 5));
    bad(&temp, "Area: a b\n# T\n", &n("a b", 1));
    let path = temp.write("note.md", "# T\nLane: behavior\n\nArea: a b\n");
    let shown = path.to_str().unwrap();
    assert_eq!(
        ItemFiles::new(&temp.root).load(shown),
        Err(ItemError::Unreadable {
            path: shown.into(),
            detail: n("a b", 4),
        })
    );
    bad(
        &temp,
        "# T\nLane: fast\nArea: a b\n",
        "lane `fast` is neither behavior nor mechanical",
    );
    bad(&temp, "Area: a b\n## Body\n", "no `# ` title line");
}

#[test] // AC 9
fn second_header_area_is_refused_before_reading_its_value() {
    let temp = Temp::new("second-line");
    bad(&temp, "# T\nArea: a\n\nArea: b\n## Body\n", &second(4, 2));
    for text in [
        "# T\nArea: a\nArea: a\n",
        "# T\nArea: a\nArea:\n",
        "# T\nArea: a\nArea: b c\n",
        "# T\nArea:\nArea: a\n",
        "# T\nArea: *\nArea: a\n",
        "# T\nArea: , ,\nArea: a\n",
    ] {
        bad(&temp, text, &second(3, 2));
    }
    bad(&temp, "\u{FEFF}Area: a\n# T\nArea: b\n", &second(3, 1));
    bad(&temp, "# T\nArea: a b\nArea: c\n", &n("a b", 2));
    assert_eq!(names(&temp, "# T\n```\nArea: a\n```\nArea: b\n"), ["b"]);
}

#[test] // AC 10
fn real_items_load_and_item_023_declares_item_files_while_old_fixtures_hold_whole() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = ItemFiles::new(&root);
    let mut count = 0;
    let mut item_023 = Vec::new();
    for entry in fs::read_dir(root.join("docs/items")).unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_file()
            || entry.path().extension().is_none_or(|e| e != "md")
        {
            continue;
        }
        count += 1;
        let name = entry.file_name().into_string().unwrap();
        let path = format!("docs/items/{name}");
        let item = files
            .load(&path)
            .unwrap_or_else(|error| panic!("{path}: {error:?}"));
        if name.starts_with("item-023-") {
            item_023.push(item);
        }
    }
    assert!(count >= 21, "only {count} real item files");
    assert_eq!(item_023.len(), 1);
    // Check the legacy fixtures before the new positive assertion so they also run on RED.
    let temp = Temp::new("fixtures");
    for (path, text, id) in [
        (
            "docs/items/item-001-state-machine.md",
            include_str!("fixtures/item-001-state-machine.md"),
            "001",
        ),
        (
            "docs/items/item-002-rounds-and-sha.md",
            include_str!("fixtures/item-002-rounds-and-sha.md"),
            "002",
        ),
    ] {
        temp.write(path, text);
        assert_eq!(
            ItemFiles::new(&temp.root).load(id).unwrap().areas(),
            &Areas::whole()
        );
    }
    assert_eq!(item_023[0].areas().names(), ["item-files"]);
}
