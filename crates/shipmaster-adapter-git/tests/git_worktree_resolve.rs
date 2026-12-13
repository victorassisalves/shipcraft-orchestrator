//! Item 060: resolve only the parent, including before a worktree exists.
#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::Worktrees;
use std::fs;
use std::os::unix::fs::symlink;
use support::*;
fn adapter(c: &Case) -> GitCli {
    GitCli::new(&c.project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}
#[test]
fn resolve_follows_a_symlinked_parent_as_git_records_it() {
    let c = Case::new("resolve-parent");
    c.baseline();
    let git = adapter(&c);
    let target = c.root.join("elsewhere");
    fs::create_dir(&target).unwrap();
    let link = c.root.join("project with spaces.orq");
    symlink(&target, &link).unwrap();
    let relative = c.root.join("rel.orq");
    symlink("elsewhere", &relative).unwrap();
    let built = link.join("item-9");
    let resolved = target.join("item-9");
    assert!(!built.exists());
    assert_eq!(git.resolve(&built), resolved);
    assert_eq!(git.resolve(&relative.join("item-9")), resolved);
    c.git(&[
        "worktree",
        "add",
        "-b",
        "item/9-x",
        built.to_str().unwrap(),
        "refs/heads/main",
    ]);
    let records = git.list().unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].path(), resolved);
    assert_eq!(git.resolve(records[1].path()), git.resolve(&built));

    let upper_target = c.root.join("ELSEWHERE");
    if fs::symlink_metadata(&upper_target).is_ok() {
        let upper_link = c.root.join("upper.orq");
        symlink(&upper_target, &upper_link).unwrap();
        let built = upper_link.join("item-8");
        c.git(&[
            "worktree",
            "add",
            "-b",
            "item/8-x",
            built.to_str().unwrap(),
            "refs/heads/main",
        ]);
        let records = git.list().unwrap();
        let record = records
            .iter()
            .find(|r| r.branch() == Some("item/8-x"))
            .unwrap();
        assert_eq!(record.path(), upper_target.join("item-8"));
        assert_eq!(git.resolve(record.path()), target.join("item-8"));
        assert_eq!(git.resolve(&built), target.join("item-8"));
    }
}
#[test]
fn resolve_keeps_a_path_whose_parent_is_real_missing_dangling_or_a_loop() {
    let c = Case::new("resolve-boundaries");
    c.baseline();
    let target = c.root.join("target");
    fs::create_dir(&target).unwrap();
    let real = c.root.join("real.orq");
    fs::create_dir(&real).unwrap();
    symlink(&target, real.join("item-7")).unwrap();
    symlink(c.root.join("missing"), c.root.join("dangling.orq")).unwrap();
    let loop_path = c.root.join("loop.orq");
    symlink(&loop_path, &loop_path).unwrap();
    let git = adapter(&c);
    for path in [
        real.join("item-9"),
        real.join("item-7"),
        c.root.join("none.orq/item-9"),
        c.root.join("dangling.orq/item-9"),
        c.root.join("loop.orq/item-9"),
    ] {
        assert_eq!(git.resolve(&path), path);
    }
}
