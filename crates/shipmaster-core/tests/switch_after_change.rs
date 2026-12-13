//! Item 059: a failed switch reports the state git left behind.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Duration;
const PATH: &str = "docs/items/item-002-rounds-and-sha.md";
const B: &str = "item/002-rounds-and-sha";
const HOOK: &str = "exit 1: post-checkout: lfs smudge failed";
fn q<T>(v: Vec<T>) -> RefCell<VecDeque<T>> {
    RefCell::new(v.into())
}
struct Fake {
    calls: RefCell<Vec<String>>,
    branches: RefCell<VecDeque<Result<String, ToolError>>>,
    create: ToolError,
}
impl Fake {
    fn new(create: ToolError, branches: Vec<Result<String, ToolError>>) -> Self {
        Self {
            calls: RefCell::new(vec![]),
            branches: q(branches),
            create,
        }
    }
    fn call(&self, s: &str) {
        self.calls.borrow_mut().push(s.into());
    }
    fn check(&self, expected: Refusal, read_after: bool) {
        let mut progress = vec![];
        let result = run_red(
            "project",
            "002",
            "main",
            Duration::from_secs(3),
            &RunPorts::new(self, self, self, self, self, self, self),
            &mut |s| progress.push(s.to_owned()),
        );
        assert_eq!(result.unwrap_err(), expected);
        assert_eq!(expected.text().lines().count(), 3);
        assert!(progress.is_empty());
        let mut calls = before_calls();
        if read_after {
            calls.push("current_branch".into());
        }
        assert_eq!(*self.calls.borrow(), calls);
    }
}
impl ShipcraftRead for Fake {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        self.call("roles");
        let codex = Role {
            agent: "codex".into(),
            model: Some("gpt-6.1-sol".into()),
            effort: Some("medium".into()),
        };
        Ok(Some(Roles {
            red: Some(codex.clone()),
            green: Some(Role {
                agent: "claude".into(),
                model: None,
                effort: None,
            }),
            review: Some(codex),
        }))
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        self.call("status");
        Ok(ProjectStatus::new("main", &[]))
    }
}
impl ShipcraftBriefs for Fake {
    fn brief(&self, phase: Phase) -> Result<Option<String>, ToolError> {
        assert_eq!(phase, Phase::Red);
        self.call("brief");
        Ok(Some(include_str!("fixtures/brief-red.md").into()))
    }
}
impl ShipcraftRed for Fake {
    fn red(&self) -> Result<String, ToolError> {
        panic!("red")
    }
}
impl ItemSource for Fake {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        assert_eq!(item, "002");
        self.call("load");
        Ok(ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();")).with_path(PATH))
    }
}
impl VcsRead for Fake {
    fn root(&self) -> Result<PathBuf, ToolError> {
        self.call("root");
        Ok("/work/project".into())
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        self.call("current_branch");
        self.branches
            .borrow_mut()
            .pop_front()
            .expect("unexpected current_branch")
    }
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError> {
        assert_eq!(name, B);
        self.call("branch_exists");
        Ok(false)
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        self.call("changed_paths");
        Ok(vec![])
    }
    fn changed_since(&self, _base: &str) -> Result<Vec<String>, ToolError> {
        panic!("changed_since")
    }
    fn is_committed(&self, path: &str) -> Result<bool, ToolError> {
        assert_eq!(path, PATH);
        self.call(&format!("is_committed:{path}"));
        Ok(true)
    }
}
impl VcsWrite for Fake {
    fn create_branch(&self, name: &str) -> Result<(), ToolError> {
        assert_eq!(name, B);
        self.call("create_branch");
        Err(self.create.clone())
    }
    fn stage_all(&self) -> Result<(), ToolError> {
        panic!("stage_all")
    }
    fn commit(&self, _message: &str) -> Result<(), ToolError> {
        panic!("commit")
    }
}
impl AgentRunner for Fake {
    fn run(&self, _req: &SessionRequest) -> Result<SessionEnd, ToolError> {
        panic!("agent run")
    }
}
fn before_calls() -> Vec<String> {
    [
        "roles",
        "status",
        "load",
        "root",
        "current_branch",
        "changed_paths",
        &format!("is_committed:{PATH}"),
        "branch_exists",
        "brief",
        "create_branch",
    ]
    .map(String::from)
    .into()
}
fn hook() -> ToolError {
    ToolError::Failed {
        what: "git switch".into(),
        detail: HOOK.into(),
    }
}
fn recovery() -> String {
    format!(
        "set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {B} to start over (this drops any commit on {B}), or finish the item by hand on {B}"
    )
}
#[test]
fn switch_failure_on_the_branch_is_refused_after_the_branch() {
    Fake::new(hook(), vec![Ok("main".into()), Ok(B.into())]).check(
        Refusal::new(me!(), "git switch failed", HOOK, &recovery()),
        true,
    );
}
#[test]
fn switch_failure_off_the_branch_keeps_the_before_line() {
    for branch in [
        Ok("main".into()),
        Err(ToolError::Failed {
            what: "git symbolic-ref".into(),
            detail: "exit 128: fatal: ref HEAD is not a symbolic ref".into(),
        }),
        Ok("item/003-other".into()),
    ] {
        Fake::new(hook(), vec![Ok("main".into()), branch]).check(
            Refusal::new(
                me!(),
                "git switch failed",
                HOOK,
                "fix what git switch reported, then run again",
            ),
            true,
        );
    }
    Fake::new(
        ToolError::Missing {
            program: "git".into(),
        },
        vec![Ok("main".into())],
    )
    .check(
        Refusal::new(
            me!(),
            "git is not installed or not on PATH",
            concat!(me!(), " run starts git and could not find it"),
            "install git or put it on PATH, then run again",
        ),
        false,
    );
    let r = Refusal::new(me!(), "x", "y", "z");
    Fake::new(ToolError::Refused(r.clone()), vec![Ok("main".into())]).check(r, false);
}

#[test]
fn a_timed_out_switch_that_left_the_branch_is_refused_after_it() {
    Fake::new(
        ToolError::TimedOut {
            what: "git switch".into(),
            detail: "timed out after 3600 s".into(),
        },
        vec![Ok("main".into()), Ok(B.into())],
    )
    .check(
        Refusal::new(
            me!(),
            "git switch failed",
            "timed out after 3600 s",
            &recovery(),
        )
        .with_code("command_deadline"),
        true,
    );
}
