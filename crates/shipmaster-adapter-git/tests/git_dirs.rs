#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{ToolError, VcsDirs};
use std::fs;
use std::path::Path;
use support::*;
fn adapter(c: &Case, p: &Path) -> GitCli {
    GitCli::new(p).with_environment(&[
        ("PATH", "/usr/bin:/bin"),
        ("HOME", c.home.to_str().unwrap()),
        ("XDG_CONFIG_HOME", c.home.to_str().unwrap()),
    ])
}
#[test] // AC 16
fn git_dirs_distinguish_main_linked_worktree_and_noncheckout_with_ceiling() {
    let c = Case::new("dirs");
    c.baseline();
    let git = adapter(&c, &c.project);
    let common = c.project.join(".git");
    assert_eq!(git.git_dir().unwrap(), common);
    assert_eq!(git.common_dir().unwrap(), common);
    let w = c.root.join("wt");
    c.git(&["worktree", "add", w.to_str().unwrap(), "-b", "side"]);
    let git = adapter(&c, &w);
    assert_eq!(git.git_dir().unwrap(), common.join("worktrees/wt"));
    assert_eq!(git.common_dir().unwrap(), common);
    let empty = c.root.join("not a checkout");
    fs::create_dir(&empty).unwrap();
    match adapter(&c, &empty).git_dir() {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "git rev-parse");
            assert!(
                detail.starts_with(&format!(
                    "{} is not the top folder of a git checkout: ",
                    empty.display()
                )),
                "{detail}"
            );
            assert!(detail.contains("not a git repository"), "{detail}");
        }
        other => panic!("expected noncheckout refusal, got {other:?}"),
    }
}
