#![cfg(unix)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_platform::{
    OpenFlags,
    links::{self, Refused},
};
use std::{
    fs::{self, OpenOptions},
    os::unix::fs::{PermissionsExt, symlink},
};
use support::Case;
#[test]
fn folders_and_open_refuse_a_symlink_below_the_root() {
    let c = Case::new("folders_and_open_refuse_a_symlink_below_the_root");
    let root = c.path();
    assert_eq!(links::folders(root, "a/b").unwrap(), root.join("a/b"));
    assert!(root.join("a/b").is_dir());
    fs::create_dir(root.join("elsewhere")).unwrap();
    symlink(root.join("elsewhere"), root.join("l")).unwrap();
    let e = links::folders(root, "l/b").unwrap_err();
    assert!(matches!(&e, Refused::Link(part) if part == "l"));
    assert_eq!(e.detail("cannot write x"), "cannot write x: l is a symlink");
    assert!(!root.join("elsewhere/b").exists());
    let target = root.join("missing");
    symlink(&target, root.join("a/f")).unwrap();
    let e = links::open(
        OpenOptions::new().write(true).create(true),
        root,
        "a/f",
        OpenFlags::default(),
    )
    .unwrap_err();
    assert!(matches!(e, Refused::Link(part) if part == "a/f"));
    assert!(!target.exists());
}
#[test]
fn open_passes_its_flags_and_real_root_refuses_a_linked_root() {
    let c = Case::new("open_passes_its_flags_and_real_root_refuses_a_linked_root");
    let root = c.path();
    links::open(
        OpenOptions::new().write(true).create(true),
        root,
        "f",
        OpenFlags {
            private: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        fs::metadata(root.join("f")).unwrap().permissions().mode() & 0o7777,
        0o600
    );
    assert_eq!(links::real_root(&root.join("missing")), Ok(()));
    assert_eq!(links::real_root(root), Ok(()));
    let link = root.join("r");
    symlink(root, &link).unwrap();
    assert_eq!(
        links::real_root(&link),
        Err(format!("{} is a symlink", link.display()))
    );
}
