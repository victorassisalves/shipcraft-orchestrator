//! Item 094: application reads and the answer clock boundary, without a binary.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_app::read::{answer, current_answers, pending, report, status};
use shipmaster_app::rules::Environment;
use shipmaster_core::{
    PendingAnswer, PendingChoice, Refusal, Timestamp, pending_answer_session_refusal,
};
use std::path::{Path, PathBuf};

const MISSING: &str = "/nonexistent-orq-094/q.toml";
const T0: &str = "2026-01-05T10:00:00.000Z";
const T1: &str = "2026-01-05T11:00:00.000Z";
const T2: &str = "2026-01-05T12:00:00.000Z";
fn t(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}
fn ans(id: &str, at: &str) -> PendingAnswer {
    PendingAnswer::new(id, Some(t(T0)), PendingChoice::Retry, t(at))
}
fn orq() -> &'static Path {
    Path::new("orq")
}
fn outside() -> Environment {
    Environment::default()
}
struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn empty_queue(name: &str) -> (Folder, PathBuf) {
    let folder = std::env::temp_dir().join(format!("orq-094-{name}-{}", std::process::id()));
    if folder.exists() {
        std::fs::remove_dir_all(&folder).unwrap();
    }
    std::fs::create_dir_all(&folder).unwrap();
    let guard = Folder(folder);
    let q = guard.0.join("q.toml");
    std::fs::write(&q, "[queue]\nnow = []\n").unwrap();
    let q = q.canonicalize().unwrap();
    (guard, q)
}
fn missing<T: std::fmt::Debug>(result: Result<T, Refusal>) -> String {
    let refusal = result.unwrap_err();
    assert_eq!(
        refusal.what(),
        "queue file /nonexistent-orq-094/q.toml cannot be read"
    );
    refusal.code().to_owned()
}

#[test]
fn status_of_a_missing_queue_file_is_refused() {
    assert_eq!(missing(status(Path::new(MISSING))), "queue_file_missing");
}

#[test]
fn pending_of_a_missing_queue_file_is_refused() {
    assert_eq!(
        missing(pending(Path::new(MISSING), orq())),
        "queue_file_missing"
    );
}

#[test]
fn an_answer_in_an_agent_session_is_refused_first() {
    assert_eq!(
        answer(
            Path::new(MISSING),
            "p1/002",
            PendingChoice::Retry,
            orq(),
            &Environment {
                agent_session: true
            }
        )
        .unwrap_err(),
        pending_answer_session_refusal("SHIPMASTER_SESSION")
    );
}

#[test]
fn an_answer_to_a_missing_queue_file_is_refused() {
    assert_eq!(
        missing(answer(
            Path::new(MISSING),
            "p1/002",
            PendingChoice::Retry,
            orq(),
            &outside()
        )),
        "queue_file_missing"
    );
}

#[test]
fn a_report_outside_a_checkout_is_refused() {
    assert_eq!(
        report("/nonexistent-orq-094/p", None).unwrap_err().code(),
        "git_failed"
    );
}

#[test]
fn an_empty_queue_has_an_empty_status() {
    let (_guard, q) = empty_queue("status");
    let read = status(&q).unwrap();
    assert_eq!(read.spec.file(), q);
    assert!(read.spec.projects().is_empty());
    assert!(read.spec.entries().is_empty());
    assert!(read.view.projects().is_empty());
    assert!(read.view.entries().is_empty());
    assert_eq!(
        read.view.to_string().lines().next().unwrap(),
        format!("{me} status of {}", q.display(), me = me!())
    );
}

#[test]
fn an_empty_queue_has_nothing_pending() {
    let (_guard, q) = empty_queue("pending");
    let view = pending(&q, orq()).unwrap();
    assert_eq!(view.file(), q);
    assert!(view.entries().is_empty());
}

#[test]
fn an_answer_to_an_unlisted_id_is_refused_and_writes_nothing() {
    let (_guard, q) = empty_queue("answer");
    let refusal = answer(&q, "p1/002", PendingChoice::Retry, orq(), &outside()).unwrap_err();
    assert_eq!(refusal.code(), "answer_id_unknown");
    let names: Vec<_> = std::fs::read_dir(q.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, [std::ffi::OsString::from("q.toml")]);
}

#[test]
fn an_answer_dated_after_the_clock_is_dropped() {
    assert_eq!(
        current_answers(vec![ans("p1/001", T0), ans("p1/002", T2)], t(T1)),
        vec![ans("p1/001", T0)]
    );
}

#[test]
fn answers_at_or_before_the_clock_keep_their_order() {
    let answers = vec![ans("p1/002", T1), ans("p1/001", T0)];
    assert_eq!(current_answers(answers.clone(), t(T1)), answers);
}
