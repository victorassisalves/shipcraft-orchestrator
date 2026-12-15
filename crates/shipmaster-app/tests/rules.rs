//! Item 093: safety checks can be called without an entry point or process environment.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_app::rules::*;
use shipmaster_core::{Refusal, RefusalCode};
const MISSING: &str = "/nonexistent-orq-093/q.toml";
const NOPROG: &str = "/nonexistent-orq-093/notify";
const INSIDE: Environment = Environment {
    agent_session: true,
};
const NEXT: &str = "give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out";
fn req<'a>(queue: Option<&'a str>, notify: Option<&'a str>, draft: bool) -> RunRequest<'a> {
    RunRequest {
        project: "/nonexistent-orq-093/p",
        item: "002",
        worktree: false,
        draft,
        queue,
        notify,
    }
}
fn refused(result: Result<RunChecked, Refusal>) -> Refusal {
    match result {
        Err(r) => r,
        Ok(_) => panic!("expected a safety refusal, got a checked run"),
    }
}
#[test]
fn each_command_refuses_in_an_agent_session() {
    for (command, expected) in [
        (
            SessionCommand::Run,
            shipmaster_core::run_session_refusal("SHIPMASTER_SESSION"),
        ),
        (
            SessionCommand::Queue,
            shipmaster_core::queue_session_refusal("SHIPMASTER_SESSION"),
        ),
        (
            SessionCommand::Answer,
            shipmaster_core::pending_answer_session_refusal("SHIPMASTER_SESSION"),
        ),
    ] {
        assert_eq!(session_refusal(command, &INSIDE), Some(expected));
        assert_eq!(session_refusal(command, &Environment::default()), None);
    }
}
#[test]
fn the_session_refusal_comes_before_every_other_check() {
    for request in [
        req(Some(MISSING), Some(NOPROG), true),
        req(None, None, false),
    ] {
        assert_eq!(
            refused(run_checks(&request, &INSIDE)),
            shipmaster_core::run_session_refusal("SHIPMASTER_SESSION")
        );
    }
}
#[test]
fn a_missing_queue_file_is_refused_before_notify() {
    for notify in [Some(NOPROG), None] {
        let r = refused(run_checks(
            &req(Some(MISSING), notify, false),
            &Environment::default(),
        ));
        assert_eq!(r.kind(), RefusalCode::QueueFileMissing);
        assert_eq!(r.code(), "queue_file_missing");
    }
}
#[test]
fn a_notify_program_that_cannot_run_is_refused() {
    for path in [NOPROG, "/nonexistent-orq-093/other"] {
        let r = refused(run_checks(
            &req(None, Some(path), false),
            &Environment::default(),
        ));
        assert_eq!(
            r.what(),
            concat!("--notify names no program ", me!(), " can run")
        );
        assert_eq!(r.why(), format!("{path} is not an executable regular file"));
        assert_eq!(r.next(), NEXT);
    }
}
#[test]
fn notify_program_names_a_relative_path() {
    for (command, path) in [
        (concat!(me!(), " queue"), "bin/notify"),
        (concat!(me!(), " run"), "notify"),
    ] {
        let r = match notify_program(command, path) {
            Err(r) => r,
            Ok(_) => panic!("a relative notify program must be refused"),
        };
        assert_eq!(
            r.what(),
            concat!("--notify names no program ", me!(), " can run")
        );
        assert_eq!(r.why(), format!("{path} is not an absolute path"));
        assert_eq!(r.next(), NEXT);
    }
}
#[test]
fn a_plain_run_takes_nothing() {
    for worktree in [false, true] {
        let request = RunRequest {
            worktree,
            ..req(None, None, false)
        };
        let checked = match run_checks(&request, &Environment::default()) {
            Ok(checked) => checked,
            Err(r) => panic!("plain run refused: {r}"),
        };
        assert!(checked.queue.is_none());
        assert!(checked.notifier.is_none());
        assert!(checked.item_lock.is_none());
    }
}
