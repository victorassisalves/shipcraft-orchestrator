#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;

use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ToolError, VcsRead};
use support::Case;

fn adapter(c: &Case, project: &std::path::Path) -> GitCli {
    GitCli::new(project).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CEILING_DIRECTORIES", c.root.to_str().unwrap()),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}

#[test] // 14
fn tags_include_packed_annotated_and_worktree_refs_but_never_branches() {
    let c = Case::new("040-tags");
    c.baseline();
    c.git(&["tag", "v0.1.0"]);
    c.git(&["tag", "-a", "ann", "-m", "ann"]);
    c.git(&["tag", "shipcraft-orchestrator-v0.2.0"]);
    c.git(&["branch", "item/002-x"]);
    c.git(&["pack-refs", "--all"]);
    for name in ["v0.1.0", "ann", "shipcraft-orchestrator-v0.2.0"] {
        assert_eq!(adapter(&c, &c.project).tag_exists(name), Ok(true));
    }
    for name in ["v9.9.9", "main", "item/002-x"] {
        assert_eq!(adapter(&c, &c.project).tag_exists(name), Ok(false));
    }
    let wt = c.root.join("wt");
    c.git(&["worktree", "add", wt.to_str().unwrap(), "-b", "wt"]);
    assert_eq!(adapter(&c, &wt).tag_exists("ann"), Ok(true));
    let empty = c.root.join("empty");
    std::fs::create_dir(&empty).unwrap();
    match adapter(&c, &empty).tag_exists("ann") {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "git show-ref");
            assert!(detail.contains("not a git repository"), "{detail}");
        }
        other => panic!("{other:?}"),
    }
}
