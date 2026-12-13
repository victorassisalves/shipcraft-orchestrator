use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{ToolError, WRONG_TEST_FILE, WrongTestFiles};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const BODY: &str = r#"{"test":"t::b","reason":"r"}"#;
struct Temp {
    root: PathBuf,
}
impl Temp {
    fn new(case: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item043-{case}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::set_permissions(&self.root, fs::Permissions::from_mode(0o755)).unwrap();
        fs::remove_dir_all(&self.root).expect("remove only this case's folder");
    }
}
#[test] // criterion 9
fn report_hard_link_and_first_component_directory_share_identity() {
    let c = Temp::new("same");
    let f = ItemFiles::new(&c.root);
    let report = c.root.join(WRONG_TEST_FILE);
    fs::write(&report, BODY).unwrap();
    fs::hard_link(&report, c.root.join("alias.json")).unwrap();
    for path in [WRONG_TEST_FILE, "alias.json"] {
        assert_eq!(f.is_report_file(&c.root, path), Ok(true), "{path}");
    }
    fs::remove_file(&report).unwrap();
    fs::create_dir(&report).unwrap();
    fs::write(report.join("x"), "x").unwrap();
    assert_eq!(f.is_report_file(&c.root, "orq-wrong-test.json/x"), Ok(true));
}
#[test] // criterion 10
fn identity_agrees_with_read_for_file_system_spellings() {
    for name in [
        "orq-wrong-te\u{fb05}.json",
        "orq-wrong-te\u{fb06}.json",
        "orq-wrong-te\u{17f}t.json",
        "Orq-Wrong-Test.json",
        "ORQ-WRONG-TEST.JSON",
    ] {
        let c = Temp::new("spelling");
        let f = ItemFiles::new(&c.root);
        fs::write(c.root.join(name), BODY).unwrap();
        let found = matches!(f.read(&c.root), Ok(Some(_)));
        assert_eq!(
            f.is_report_file(&c.root, name),
            Ok(found),
            "{name}, read found={found}"
        );
    }
}
#[test] // criterion 11: control
fn different_files_symlinks_nested_names_and_missing_paths_are_not_report() {
    let c = Temp::new("different");
    let f = ItemFiles::new(&c.root);
    fs::write(c.root.join("other.json"), BODY).unwrap();
    for path in ["other.json", WRONG_TEST_FILE] {
        assert_eq!(f.is_report_file(&c.root, path), Ok(false));
    }
    let report = c.root.join(WRONG_TEST_FILE);
    fs::write(&report, BODY).unwrap();
    symlink(WRONG_TEST_FILE, c.root.join("link.json")).unwrap();
    fs::create_dir(c.root.join("docs")).unwrap();
    fs::hard_link(&report, c.root.join("docs/alias.json")).unwrap();
    for path in ["other.json", "link.json", "docs/alias.json", "gone.json"] {
        assert_eq!(f.is_report_file(&c.root, path), Ok(false), "{path}");
    }
}
#[test] // criterion 12
fn unreadable_root_returns_identity_comparison_error() {
    let c = Temp::new("denied");
    let f = ItemFiles::new(&c.root);
    fs::write(c.root.join(WRONG_TEST_FILE), BODY).unwrap();
    fs::write(c.root.join("x.json"), BODY).unwrap();
    fs::set_permissions(&c.root, fs::Permissions::from_mode(0o600)).unwrap();
    if !matches!(fs::symlink_metadata(c.root.join(WRONG_TEST_FILE)), Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied)
    {
        fs::set_permissions(&c.root, fs::Permissions::from_mode(0o755)).unwrap();
        panic!("criterion 12 needs a user whose lstat is refused (not root)");
    }
    let result = f.is_report_file(&c.root, "x.json");
    fs::set_permissions(&c.root, fs::Permissions::from_mode(0o755)).unwrap();
    match result {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, WRONG_TEST_FILE);
            assert!(
                detail.starts_with("orq-wrong-test.json cannot be compared with x.json: "),
                "{detail}"
            );
        }
        other => panic!("expected comparison error, got {other:?}"),
    }
}
