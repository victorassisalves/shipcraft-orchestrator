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
use shipmaster_core::{ToolError, WRONG_TEST_FILE, WrongTestFiles, WrongTestReport};
#[test] // criterion 3
fn kept_report_reads_exact_path_with_the_same_checks_as_checkout_report() {
    let c = Temp::new("039-kept");
    let f = ItemFiles::new(&c.root);
    let k = c.root.join("green-1.json");
    let p = c.root.join(WRONG_TEST_FILE);
    assert_eq!(f.read_kept(&k), Ok(None));
    let valid = br#"{"test":"t::b","reason":"The item says 4.","x":1}"#;
    c.write("green-1.json", std::str::from_utf8(valid).unwrap());
    assert_eq!(
        f.read_kept(&k),
        Ok(WrongTestReport::new("t::b", "The item says 4."))
    );
    assert_eq!(fs::read(&k).unwrap(), valid);
    // A conflicting top-level report must never supply a kept read.
    fs::write(&p, "[]").unwrap();
    assert_eq!(
        f.read_kept(&k),
        Ok(WrongTestReport::new("t::b", "The item says 4."))
    );
    for (bytes, detail) in [
        (
            b"[]".to_vec(),
            "orq-wrong-test.json is not a JSON object with the strings test and reason",
        ),
        (vec![b' '; 65537], "orq-wrong-test.json is over 65536 bytes"),
    ] {
        fs::write(&k, &bytes).unwrap();
        fs::write(&p, &bytes).unwrap();
        let expected = Err(ToolError::Failed {
            what: WRONG_TEST_FILE.into(),
            detail: detail.into(),
        });
        assert_eq!(f.read_kept(&k), expected);
        assert_eq!(f.read_kept(&k), f.read(&c.root));
    }
    fs::remove_file(&k).unwrap();
    fs::remove_file(&p).unwrap();
    fs::create_dir(&k).unwrap();
    fs::create_dir(&p).unwrap();
    assert_eq!(
        f.read_kept(&k),
        Err(ToolError::Failed {
            what: WRONG_TEST_FILE.into(),
            detail: "orq-wrong-test.json is not a regular file".into()
        })
    );
    assert_eq!(f.read_kept(&k), f.read(&c.root));
}
