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
            "item040-{name}-{}-{stamp}-{}",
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
use shipmaster_core::{
    ItemError, ItemSource, ItemSpec, ItemTexts, Lane, ReleaseTag, ReportedAt, ShippedFix,
};

fn load(temp: &Temp, text: &str) -> Result<ItemSpec, ItemError> {
    temp.write("note.md", text);
    ItemFiles::new(&temp.root).load("note.md")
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

const TAG: &str = "v0.1.0";
const AT: &str = "2026-12-08T10:00-03:00";
fn fix() -> ShippedFix {
    ShippedFix::new(ReleaseTag::parse(TAG), ReportedAt::parse(AT))
}

fn d1(n: usize, v: &str) -> String {
    format!(
        "line {n}: release `{v}` is not `unknown` or 1 to 100 ASCII letters, digits, `.`, `-`, `_` and `+` starting with a letter or digit, with no `..`, not ending in `.` or `.lock`"
    )
}
fn d2(n: usize, v: &str) -> String {
    format!(
        "line {n}: time `{v}` is not a time like 2026-10-31T00:36-03:00: a real date, `T`, hours and minutes, optional seconds, then `Z` or an offset like `-03:00`; remove the line when the time is not known"
    )
}

fn shipped(temp: &Temp, text: &str) -> Option<ShippedFix> {
    load(temp, text).unwrap().shipped_fix().cloned()
}
#[test] // 10
fn shipped_fix_headers_load_with_shared_text_rules_and_ignore_examples() {
    let temp = Temp::new("headers");
    for text in [
        "# T\nFixes release: v0.1.0\nReported at: 2026-12-08T10:00-03:00\n## Body\n",
        "# T\nReported at:  2026-12-08T10:00-03:00 \nFixes release:   v0.1.0  \n",
    ] {
        assert_eq!(shipped(&temp, text), Some(fix()));
    }
    for text in [
        "# T\nFixes release:v0.1.0\n",
        "\u{FEFF}Fixes release: v0.1.0\n# T\n",
    ] {
        assert_eq!(
            shipped(&temp, text),
            Some(ShippedFix::new(ReleaseTag::parse(TAG), None))
        );
    }
    for value in ["unknown", "UNKNOWN", "Unknown"] {
        assert_eq!(
            shipped(&temp, &format!("# T\nFixes release: {value}\n")),
            Some(ShippedFix::new(None, None))
        );
    }
    let s = load(&temp, "# T\nArea: cli\nLane: behavior\nFixes release: v0.1.0\nReported at: 2026-12-08T10:00-03:00\n").unwrap();
    assert_eq!(s.areas().names(), ["cli"]);
    assert_eq!(s.lane(), Lane::Behavior);
    assert_eq!(s.shipped_fix(), Some(&fix()));
    let files = ItemFiles::new(&temp.root);
    let path = "docs/items/item-002-x.md";
    assert_eq!(
        files
            .load_text(path, "# T\nFixes release: v0.1.0\n")
            .unwrap()
            .shipped_fix(),
        Some(&ShippedFix::new(ReleaseTag::parse(TAG), None))
    );
    assert_eq!(
        files.load_text(path, "# T\nFixes release: -v1\n"),
        Err(ItemError::Unreadable {
            path: path.into(),
            detail: d1(2, "-v1")
        })
    );
    for text in [
        "# T\n",
        "# T\n```\nFixes release: v0.1.0\n```\n",
        "# T\n## Body\nFixes release: v0.1.0\n",
        "# T\n Fixes release: v0.1.0\n",
        "# T\nfixes release: v0.1.0\n",
    ] {
        assert_eq!(shipped(&temp, text), None, "{text:?}");
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(
        ItemFiles::new(&root)
            .load("docs/items/item-040-red-fix-flags.md")
            .unwrap()
            .shipped_fix(),
        None
    );
}
#[test] // 11
fn invalid_headers_refuse_with_physical_lines_escaped_values_and_error_priority() {
    let temp = Temp::new("refusals");
    for (text, detail) in [
        ("# T\nFixes release: -v1\n", d1(2, "-v1")),
        ("# T\nFixes release:\n", d1(2, "")),
        ("# T\nFixes release: v1 2\n", d1(2, "v1 2")),
        ("# T\nFixes release: v1\u{7}\n", d1(2, "v1\\u{7}")),
        ("# T\nFixes release: v0.1.0\nReported at: 2026-02-30T00:36-03:00\n", d2(3, "2026-02-30T00:36-03:00")),
        ("# T\nFixes release: unknown\nReported at: 2026-10-31T00:36\n", d2(3, "2026-10-31T00:36")),
        ("# T\nFixes release: v1\nFixes release: v2\n", "line 3: a second `Fixes release:` line (the first is line 2)".into()),
        ("# T\nFixes release: v1\nReported at: 2026-10-31T03:36Z\nReported at: 2026-10-31T03:36Z\n", "line 4: a second `Reported at:` line (the first is line 3)".into()),
        ("# T\nReported at: 2026-12-08T10:00-03:00\n", "line 2: a `Reported at:` line needs a `Fixes release:` line (its value may be `unknown`)".into()),
        ("# T\nLane: mechanical\nFixes release: v0.1.0\n", "line 3: a `Fixes release:` line needs the behavior lane: a fix of a shipped release changes behavior".into()),
        ("# T\nLane: mechanical\nFixes release: unknown\n", "line 3: a `Fixes release:` line needs the behavior lane: a fix of a shipped release changes behavior".into()),
        ("# T\nArea: a b\nFixes release: -v1\n", "line 2: area `a b` is not `*` or 1 to 40 ASCII letters, digits, `-` and `_` starting with a letter or digit".into()),
        ("# T\nFixes release: -v1\nFixes release: v1\n", d1(2, "-v1")),
        ("# T\nFixes release: v1\nFixes release: -v1\n", "line 3: a second `Fixes release:` line (the first is line 2)".into()),
        ("# T\nReported at: x\n", d2(2, "x")),
        ("# T\nLane: mechanical\nReported at: 2026-10-31T03:36Z\n", "line 3: a `Reported at:` line needs a `Fixes release:` line (its value may be `unknown`)".into()),
    ] { bad(&temp, text, &detail); }
}
