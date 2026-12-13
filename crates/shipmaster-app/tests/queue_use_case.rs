//! Item 097: the queue's application interface, without a binary.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_app::queue::{PreparedQueue, QueueHandle, prepare};
use shipmaster_app::rules::{Environment, SessionCommand, notify_program, session_refusal};
use shipmaster_core::Refusal;
use std::any::TypeId;
use std::path::{Path, PathBuf};

const MISSING: &str = "/nonexistent-orq-097/q.toml";

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn queue_file(name: &str, run: &str) -> (Folder, PathBuf) {
    let folder = std::env::temp_dir().join(format!("orq-097-{name}-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let guard = Folder(folder);
    let file = guard.0.join("q.toml");
    std::fs::write(&file, format!("[queue]\nnow = []\n{run}")).unwrap();
    (guard, file.canonicalize().unwrap())
}
fn notify_flag(path: &Path) -> String {
    format!(
        "[run]\nflags = [{}]\n",
        serde_json::json!(format!("--notify={}", path.display()))
    )
}
fn program() -> PathBuf {
    std::env::current_exe().unwrap()
}
fn refused<T>(result: Result<T, Refusal>) -> Refusal {
    match result {
        Err(refusal) => refusal,
        Ok(_) => panic!("expected a queue refusal"),
    }
}

#[test]
fn a_queue_in_an_agent_session_is_refused_before_its_file_is_read() {
    let env = Environment {
        agent_session: true,
    };
    assert_eq!(
        refused(prepare(Path::new(MISSING), &env)),
        session_refusal(SessionCommand::Queue, &env).unwrap()
    );
}

#[test]
fn a_missing_queue_file_is_refused_as_orq_status_refuses_it() {
    let expected = shipmaster_app::read::status(Path::new(MISSING)).unwrap_err();
    assert_eq!(expected.code(), "queue_file_missing");
    assert_eq!(
        refused(prepare(Path::new(MISSING), &Environment::default())),
        expected
    );
}

#[test]
fn an_unusable_notify_program_is_refused_for_orq_queue() {
    for path in ["/nonexistent-orq-097/notify", "bin/notify"] {
        let (_guard, file) = queue_file("bad-notify", &notify_flag(Path::new(path)));
        assert_eq!(
            refused(prepare(&file, &Environment::default())),
            refused(notify_program(concat!(me!(), " queue"), path))
        );
    }
}

#[test]
fn a_queue_without_notify_gives_no_handle() {
    let (_guard, file) = queue_file("plain", "");
    let prepared = match prepare(&file, &Environment::default()) {
        Ok(prepared) => prepared,
        Err(refusal) => panic!("plain queue refused: {refusal}"),
    };
    assert!(prepared.handle().is_none());
}

#[test]
fn a_queue_with_a_notify_program_gives_a_handle() {
    let (_guard, file) = queue_file("notify", &notify_flag(&program()));
    let prepared = match prepare(&file, &Environment::default()) {
        Ok(prepared) => prepared,
        Err(refusal) => panic!("queue with notify refused: {refusal}"),
    };
    assert!(prepared.handle().is_some());
}

#[test]
fn the_prepared_queue_and_its_handle_can_move_to_a_thread() {
    fn moves<T: Send + 'static>() {}
    moves::<PreparedQueue>();
    moves::<QueueHandle>();
}

#[test]
fn the_entry_reaches_the_core_names_through_orq_app() {
    assert_eq!(
        TypeId::of::<shipmaster_app::Refusal>(),
        TypeId::of::<shipmaster_core::Refusal>()
    );
    assert_eq!(
        TypeId::of::<shipmaster_app::RefusalCode>(),
        TypeId::of::<shipmaster_core::RefusalCode>()
    );
    assert_eq!(
        TypeId::of::<shipmaster_app::PendingChoice>(),
        TypeId::of::<shipmaster_core::PendingChoice>()
    );
    assert_eq!(
        TypeId::of::<shipmaster_app::RunEvent>(),
        TypeId::of::<shipmaster_core::RunEvent>()
    );
    assert_eq!(
        TypeId::of::<dyn shipmaster_app::QueueStop>(),
        TypeId::of::<dyn shipmaster_core::QueueStop>()
    );
    assert_eq!(
        shipmaster_app::merge_wait_minutes("5"),
        shipmaster_core::merge_wait_minutes("5")
    );
    assert_eq!(
        shipmaster_app::refusal_arg::ARGUMENT,
        shipmaster_core::refusal_arg::ARGUMENT
    );
}
