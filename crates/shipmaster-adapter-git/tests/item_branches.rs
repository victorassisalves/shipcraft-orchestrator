//! Criterion 15: local item branches only, no writes.
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ItemBranches, ToolError};
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
};
use support::Case;
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    path: PathBuf,
    mode: u32,
    kind: &'static str,
    bytes: Vec<u8>,
    modified: std::time::SystemTime,
}
fn snap(root: &Path) -> Vec<Stamp> {
    fn walk(p: &Path, out: &mut Vec<Stamp>) {
        let m = fs::symlink_metadata(p).unwrap();
        let (kind, bytes) = if m.file_type().is_symlink() {
            (
                "link",
                fs::read_link(p)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            )
        } else if m.is_dir() {
            ("dir", vec![])
        } else {
            ("file", fs::read(p).unwrap())
        };
        out.push(Stamp {
            path: p.into(),
            mode: m.permissions().mode(),
            kind,
            bytes,
            modified: m.modified().unwrap(),
        });
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(&e.unwrap().path(), out);
            }
        }
    }
    let mut out = vec![];
    walk(root, &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

#[test]
fn item_branches_are_sorted_local_names_and_git_errors_keep_the_command() {
    let c = Case::new("028-branches");
    c.baseline();
    for b in ["item/901-a", "item/02-b", "itemx", "feature/item/3"] {
        c.git(&["branch", b]);
    }
    let before = snap(&c.project);
    assert_eq!(
        GitCli::new(&c.project).item_branches(),
        Ok(vec!["item/02-b".into(), "item/901-a".into()])
    );
    assert_eq!(snap(&c.project), before);
    let c2 = Case::new("028-no-branches");
    c2.baseline();
    let before = snap(&c2.project);
    assert_eq!(GitCli::new(&c2.project).item_branches(), Ok(vec![]));
    assert_eq!(snap(&c2.project), before);
    let plain = c.root.join("plain");
    fs::create_dir(&plain).unwrap();
    match GitCli::new(&plain).item_branches() {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "git for-each-ref");
            assert!(detail.starts_with("exit 128"), "{detail}");
        }
        other => panic!("expected git failure: {other:?}"),
    }
}
