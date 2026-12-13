#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;

use shipmaster_adapter_git::GitCli;
use shipmaster_core::VcsRead;
use support::Case;

fn adapter(c: &Case) -> GitCli {
    GitCli::new(&c.project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}

#[test] // AC 31
fn current_branch_returns_exact_branch_names_despite_matching_tags() {
    let c = Case::new("git-branch-tags");
    c.baseline();
    let git = adapter(&c);

    c.git(&["tag", "main"]);
    let main = git.current_branch().unwrap();
    c.git(&["switch", "-c", "item/002-x"]);
    c.git(&["tag", "item/002-x"]);
    let item = git.current_branch().unwrap();

    assert_eq!([main, item], ["main", "item/002-x"]);
}

#[test] // AC 32
fn changed_since_uses_base_branch_instead_of_matching_older_tag() {
    let c = Case::new("git-diff-tag");
    c.baseline();
    c.git(&["tag", "main"]);
    c.write("second.txt", "second main commit\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "second main commit"]);
    c.git(&["switch", "-c", "item/002-x"]);
    c.write("t.rs", "// item change\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "item commit"]);

    assert_eq!(adapter(&c).changed_since("main").unwrap(), ["t.rs"]);
}
