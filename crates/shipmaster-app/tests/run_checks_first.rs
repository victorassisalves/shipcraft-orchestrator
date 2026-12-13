//! Item 100: every prepared write run has passed the use case's safety checks.
use shipmaster_adapter_journal::ItemLockFiles;
use shipmaster_app::rules::{Environment, RunRequest, SessionCommand, run_checks, session_refusal};
use shipmaster_app::run::{RunOptions, check_and_prepare};
use shipmaster_core::{ItemLocks, Refusal};
use std::path::{Path, PathBuf};

const MISSING: &str = "/nonexistent-orq-100/q.toml";
const NOPROG: &str = "/nonexistent-orq-100/notify";
const ITEM: &str = "100";

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn fixture(name: &str, listed: bool) -> (Folder, String, String) {
    let folder = std::env::temp_dir().join(format!("orq-100-{name}-{}", std::process::id()));
    if folder.exists() {
        std::fs::remove_dir_all(&folder).unwrap();
    }
    std::fs::create_dir(&folder).unwrap();
    let guard = Folder(folder.canonicalize().unwrap());
    let project = guard.0.join("project");
    std::fs::create_dir(&project).unwrap();
    let project = project.to_str().unwrap().to_owned();
    let queue = guard.0.join("q.toml");
    let mut text = "[limits]\nsessions = 1\nrunners = 1\n".to_owned();
    if listed {
        text.push_str(&format!(
            "[projects.p1]\npath = {}\n",
            serde_json::to_string(&project).unwrap()
        ));
    }
    std::fs::write(&queue, text).unwrap();
    (guard, project, queue.to_str().unwrap().to_owned())
}
fn req<'a>(project: &'a str, queue: Option<&'a str>, notify: Option<&'a str>) -> RunRequest<'a> {
    RunRequest {
        project,
        item: ITEM,
        queue,
        notify,
        ..RunRequest::default()
    }
}
fn refused<T>(result: Result<T, Refusal>) -> Refusal {
    match result {
        Err(refusal) => refusal,
        Ok(_) => panic!("expected a safety refusal"),
    }
}
fn item_lock(queue: &str) -> (bool, Option<u32>) {
    let state = ItemLockFiles::new(Path::new(&format!("{queue}.orq")))
        .probe("p1", ITEM)
        .unwrap()
        .expect("the item lock file remains after preparation");
    (state.held(), state.holder().map(|holder| holder.pid()))
}

#[test]
fn a_write_run_in_an_agent_session_is_refused_before_its_checks() {
    let env = Environment {
        agent_session: true,
    };
    for request in [
        req("/nonexistent-orq-100/p", Some(MISSING), Some(NOPROG)),
        req("/nonexistent-orq-100/p", None, None),
    ] {
        assert_eq!(
            refused(check_and_prepare(&request, RunOptions::default(), &env)),
            session_refusal(SessionCommand::Run, &env).unwrap()
        );
    }
}

#[test]
fn each_refusal_of_the_checks_comes_back_unchanged() {
    let (_guard, project, queue) = fixture("unlisted", false);
    let env = Environment::default();
    for request in [
        req(&project, Some(MISSING), Some(NOPROG)),
        req(&project, None, Some(NOPROG)),
        req(&project, None, Some("bin/notify")),
        req(&project, Some(&queue), None),
    ] {
        assert_eq!(
            refused(check_and_prepare(&request, RunOptions::default(), &env)),
            refused(run_checks(&request, &env))
        );
    }
}

#[test]
fn a_plain_write_run_is_prepared() {
    let (_guard, project, _queue) = fixture("plain", false);
    for worktree in [false, true] {
        let request = RunRequest {
            worktree,
            ..req(&project, None, None)
        };
        let options = RunOptions {
            pack: true,
            ci_cap: Some(2),
            merge_wait: Some(5),
            ..RunOptions::default()
        };
        if let Err(refusal) = check_and_prepare(&request, options, &Environment::default()) {
            panic!("plain write run refused (worktree={worktree}): {refusal}");
        }
    }
}

#[test]
fn a_prepared_queue_run_holds_its_item_lock() {
    let (_guard, project, queue) = fixture("held", true);
    let prepared = match check_and_prepare(
        &req(&project, Some(&queue), None),
        RunOptions::default(),
        &Environment::default(),
    ) {
        Ok(prepared) => prepared,
        Err(refusal) => panic!("queue run refused: {refusal}"),
    };
    assert_eq!(item_lock(&queue), (true, Some(std::process::id())));
    drop(prepared);
}

#[test]
fn a_prepared_run_dropped_before_it_runs_frees_its_item_lock() {
    let (_guard, project, queue) = fixture("dropped", true);
    for _ in 0..2 {
        let prepared = match check_and_prepare(
            &req(&project, Some(&queue), None),
            RunOptions::default(),
            &Environment::default(),
        ) {
            Ok(prepared) => prepared,
            Err(refusal) => panic!("queue run refused: {refusal}"),
        };
        drop(prepared);
        assert_eq!(item_lock(&queue), (false, Some(std::process::id())));
    }
}
