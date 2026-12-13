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
            "item018-{name}-{}-{stamp}-{}",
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
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary project");
    }
}
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{PackFiles, ToolError};
use std::os::unix::fs::symlink;
fn refused(path: &str) -> ToolError {
    ToolError::Failed {
        what: "pack".into(),
        detail: format!("{path} is not a regular file inside the checkout"),
    }
}
#[test] // 15: exact bytes, missing file, invalid UTF-8, and a folder.
fn pack_text_reads_regular_utf8_exactly_and_reports_errors() {
    let c = Temp::new("text");
    let d = c.root.join("checkout");
    fs::create_dir(&d).unwrap();
    let f = ItemFiles::new(&d);
    fs::write(d.join("AGENTS.md"), b"# rules\r\nx\n\n").unwrap();
    assert_eq!(f.text("AGENTS.md"), Ok(Some("# rules\r\nx\n\n".into())));
    assert_eq!(f.text("architecture/blueprint.toml"), Ok(None));
    fs::write(d.join("bad.md"), [0xff, 0xfe]).unwrap();
    match f.text("bad.md") {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "pack");
            assert!(detail.starts_with("cannot read bad.md: "));
        }
        other => panic!("{other:?}"),
    }
    fs::create_dir(d.join("docs")).unwrap();
    assert_eq!(f.text("docs"), Err(refused("docs")));
}
#[test] // 15 boundary: all links, including internal and dangling; invalid paths.
fn pack_text_refuses_links_and_paths_outside_checkout_without_reading() {
    let c = Temp::new("links");
    let d = c.root.join("checkout");
    let o = c.root.join("other");
    fs::create_dir(&d).unwrap();
    fs::create_dir(&o).unwrap();
    fs::write(o.join("secret.txt"), "TOPSECRET").unwrap();
    fs::write(o.join("blueprint.toml"), "TOPSECRET").unwrap();
    fs::write(d.join("real.md"), "internal").unwrap();
    symlink(o.join("secret.txt"), d.join("AGENTS.md")).unwrap();
    symlink(&o, d.join("architecture")).unwrap();
    symlink(o.join("none"), d.join("gone.md")).unwrap();
    symlink(d.join("real.md"), d.join("inside.md")).unwrap();
    let f = ItemFiles::new(&d);
    for p in [
        "AGENTS.md",
        "architecture/blueprint.toml",
        "gone.md",
        "inside.md",
    ] {
        let got = f.text(p);
        assert!(!format!("{got:?}").contains("TOPSECRET"));
        assert_eq!(got, Err(refused(p)));
    }
    for p in ["", "/etc/hosts", "../x", "a/../../x"] {
        let label = if p.is_empty() { "the empty path" } else { p };
        assert_eq!(
            f.text(p),
            Err(ToolError::Failed {
                what: "pack".into(),
                detail: format!("{label} is not a path inside the checkout")
            })
        );
    }
}
#[test] // 16: multiline double, single and escaped quotes, byte values and stop line.
fn env_names_never_return_values_and_stop_at_first_bad_name() {
    let c = Temp::new("dotenv");
    let f = ItemFiles::new(&c.root);
    assert_eq!(f.env_names(), Ok(vec![]));
    let mut bytes=b"# comment\n\nDB_PASSWORD=hunter2\nexport API_KEY=\"k=v\"\n  SPACED = x\nMULTI=\"line one\nNOT_A_NAME=inside\n\"\nJSON=\"{\\\"a\\\": 1,\nc2tfbGl2ZV9zZWNyZXQ=\n}\"\nSINGLE='it\\'\nLATIN=".to_vec();
    bytes.extend_from_slice(&[0xe9, 0x74, 0xe9]);
    bytes.extend_from_slice(b"\nEMPTY=\nONE='a'\nDB_PASSWORD=again\nbad name=1\nLATER=1\n");
    fs::write(c.root.join(".env"), bytes).unwrap();
    let got = f.env_names();
    for s in ["hunter2", "k=v", "inside", "c2tf", "again", "LATER"] {
        assert!(!format!("{got:?}").contains(s));
    }
    assert_eq!(
        got,
        Ok([
            "DB_PASSWORD",
            "API_KEY",
            "SPACED",
            "MULTI",
            "JSON",
            "SINGLE",
            "LATIN",
            "EMPTY",
            "ONE",
            "DB_PASSWORD"
        ]
        .map(String::from)
        .to_vec())
    );
}
#[test] // 16 boundary: same file checks as text; unclosed quotes stop names.
fn env_names_refuse_non_files_and_ignore_unclosed_value_tail() {
    let c = Temp::new("env-checks");
    let f = ItemFiles::new(&c.root);
    let p = c.root.join(".env");
    fs::create_dir(&p).unwrap();
    assert_eq!(f.env_names(), Err(refused(".env")));
    fs::remove_dir(&p).unwrap();
    fs::write(c.root.join("real.env"), "SECRET=x\n").unwrap();
    symlink(c.root.join("real.env"), &p).unwrap();
    assert_eq!(f.env_names(), Err(refused(".env")));
    fs::remove_file(&p).unwrap();
    for value in [
        "A=`open\nB=secret\n",
        "A='open\nB=secret\n",
        "A=\"open\nB=secret\n",
    ] {
        fs::write(&p, value).unwrap();
        assert_eq!(f.env_names(), Ok(vec!["A".into()]));
    }
}
