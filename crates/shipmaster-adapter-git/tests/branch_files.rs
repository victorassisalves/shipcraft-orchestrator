//! Item 035, criterion 5: committed branch blobs and read-only failures.
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{BranchFiles, ToolError};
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

fn fail_prefix(result: Result<String, ToolError>, what: &str, start: &str) {
    match result {
        Err(ToolError::Failed { what: got, detail }) => {
            assert_eq!(got, what);
            assert!(detail.starts_with(start), "{detail}");
        }
        other => panic!("expected {what} failure: {other:?}"),
    }
}
#[test] // AC 5
fn reads_only_branch_tip_blobs_and_preserves_the_repository_on_every_outcome() {
    const I: &str = "docs/items/item-901-x.md";
    let c = Case::new("035-branch-files");
    c.init();
    c.write(I, "A\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "A"]);
    c.git(&["switch", "-c", "item/901-x"]);
    c.write(I, "B\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "B"]);
    fs::write(c.project.join("docs/items/item-902-y.md"), [0xff, 0xfe]).unwrap();
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "binary"]);
    c.git(&["switch", "-c", "other", "main"]);
    c.write(I, "C\n");
    let before = snap(&c.project);
    let g = GitCli::new(&c.project);
    assert_eq!(g.file_at("main", I), Ok("A\n".into()));
    assert_eq!(g.file_at("item/901-x", I), Ok("B\n".into()));
    for (branch, path) in [
        ("main", "docs/items/missing.md"),
        ("nope", I),
        ("main", "docs/items"),
    ] {
        fail_prefix(g.file_at(branch, path), "git cat-file", "exit 128");
    }
    assert_eq!(
        g.file_at("item/901-x", "docs/items/item-902-y.md"),
        Err(ToolError::Failed {
            what: "git cat-file".into(),
            detail: "refs/heads/item/901-x:docs/items/item-902-y.md is not UTF-8".into(),
        })
    );
    for p in [
        "",
        "/etc/hosts",
        "../x.md",
        "docs/../docs/items/item-901-x.md",
        "./docs/items/item-901-x.md",
    ] {
        assert_eq!(
            g.file_at("main", p),
            Err(ToolError::Failed {
                what: "git cat-file".into(),
                detail: format!("path \"{}\" is not inside the project", p.escape_debug()),
            })
        );
    }
    assert_eq!(snap(&c.project), before);
}
