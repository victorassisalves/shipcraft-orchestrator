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
#[test] // criterion 6
fn report_file_requires_regular_bounded_utf8_object_and_filters_report() {
    let c = Temp::new("037-report");
    let f = ItemFiles::new(&c.root);
    let p = c.root.join(WRONG_TEST_FILE);
    assert_eq!(f.read(&c.root), Ok(None));
    let valid = br#"{"test":"t::b","reason":"The item says 4.","extra":1}"#;
    fs::write(&p, valid).unwrap();
    assert_eq!(
        f.read(&c.root),
        Ok(WrongTestReport::new("t::b", "The item says 4."))
    );
    let check = |detail: &str| {
        assert_eq!(
            f.read(&c.root),
            Err(ToolError::Failed {
                what: WRONG_TEST_FILE.into(),
                detail: detail.into()
            })
        )
    };
    for bytes in [
        b"[]".as_slice(),
        br#"{"test":"t::b"}"#,
        br#"{"test":1,"reason":"r"}"#,
        &[0xff, 0xfe],
    ] {
        fs::write(&p, bytes).unwrap();
        check("orq-wrong-test.json is not a JSON object with the strings test and reason");
    }
    fs::write(&p, br#"{"test":" ","reason":"r"}"#).unwrap();
    check("orq-wrong-test.json has an empty test or reason, or a test over 1024 bytes");
    fs::write(&p, vec![b' '; 65537]).unwrap();
    check("orq-wrong-test.json is over 65536 bytes");
    let mut max = valid.to_vec();
    max.resize(65536, b' ');
    fs::write(&p, max).unwrap();
    assert_eq!(
        f.read(&c.root),
        Ok(WrongTestReport::new("t::b", "The item says 4."))
    );
    fs::remove_file(&p).unwrap();
    fs::create_dir(&p).unwrap();
    check("orq-wrong-test.json is not a regular file");
    fs::remove_dir(&p).unwrap();
    let target = c.write("valid.json", std::str::from_utf8(valid).unwrap());
    std::os::unix::fs::symlink(target, &p).unwrap();
    check("orq-wrong-test.json is not a regular file");
}
