#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{Sha, ToolError, VcsRange};
use support::*;
#[test] // criterion 21
fn changed_from_includes_both_rename_paths_sorted_and_rejects_unknown_commit() {
    let c = Case::new("range");
    c.init();
    c.write("a.txt", "a\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "one"]);
    let c1 = c.git(&["rev-parse", "HEAD"]);
    c.git(&["mv", "a.txt", "b.txt"]);
    c.git(&["commit", "-m", "two"]);
    c.write("src/x.rs", "x\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "three"]);
    c.write("untracked", "excluded");
    let git = GitCli::new(&c.project).with_environment(&[
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ]);
    assert_eq!(
        git.changed_from(&Sha::parse(&c1).unwrap()).unwrap(),
        ["a.txt", "b.txt", "src/x.rs"]
    );
    assert!(
        git.changed_from(&Sha::parse(&c.git(&["rev-parse", "HEAD"])).unwrap())
            .unwrap()
            .is_empty()
    );
    assert!(
        matches!(git.changed_from(&Sha::parse(&"0".repeat(40)).unwrap()), Err(ToolError::Failed { what, .. }) if what == "git diff")
    );
}
