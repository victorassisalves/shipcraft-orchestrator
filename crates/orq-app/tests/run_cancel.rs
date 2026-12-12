//! Item 081: pre-cancelled runs start nothing and retain the CLI's queue lock.
use orq_adapter_journal::ItemLockFiles;
use orq_app::rules::{Environment, RunRequest};
use orq_app::run::{RunEnd, RunOptions, check_and_prepare};
use orq_core::ItemLocks;
use orq_platform::Cancel;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::SeqCst},
};

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("orq-081-{name}-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_run_cancelled_before_it_starts_runs_nothing() {
    let folder = Folder::new("plain");
    for worktree in [false, true] {
        let prepared = match check_and_prepare(
            &RunRequest {
                project: folder.0.to_str().unwrap(),
                item: "081",
                worktree,
                draft: false,
                queue: None,
                notify: None,
            },
            RunOptions::default(),
            &Environment::default(),
        ) {
            Ok(prepared) => prepared,
            Err(refusal) => panic!("preparation refused: {refusal}"),
        };
        let cancel = Cancel::new();
        cancel.cancel();
        let notices = Arc::new(AtomicUsize::new(0));
        let events = Arc::new(AtomicUsize::new(0));
        let n = Arc::clone(&notices);
        let e = Arc::clone(&events);
        let end = prepared.run_until_cancelled(
            &cancel,
            Arc::new(move |_| {
                n.fetch_add(1, SeqCst);
            }),
            Box::new(move |_| {
                e.fetch_add(1, SeqCst);
            }),
        );
        let RunEnd::Interrupted(interrupted) = end else {
            panic!("pre-cancelled run finished instead of interrupting");
        };
        assert_eq!(
            interrupted.refusal("SIGTERM"),
            Some(orq_core::interrupted_refusal("SIGTERM", None, None, "main"))
        );
        assert_eq!(interrupted.worktree_kept(), None);
        assert_eq!(notices.load(SeqCst), 0);
        assert_eq!(events.load(SeqCst), 0);
        assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 0);
    }
}

#[test]
fn a_queue_run_cancelled_before_it_starts_keeps_its_item_lock() {
    let folder = Folder::new("queue");
    let project = folder.0.join("project");
    std::fs::create_dir(&project).unwrap();
    let queue = folder.0.join("q.toml");
    std::fs::write(
        &queue,
        format!(
            "[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = {}\n",
            serde_json::to_string(project.to_str().unwrap()).unwrap()
        ),
    )
    .unwrap();
    let prepared = match check_and_prepare(
        &RunRequest {
            project: project.to_str().unwrap(),
            item: "081",
            queue: Some(queue.to_str().unwrap()),
            ..RunRequest::default()
        },
        RunOptions::default(),
        &Environment::default(),
    ) {
        Ok(prepared) => prepared,
        Err(refusal) => panic!("queue preparation refused: {refusal}"),
    };
    let cancel = Cancel::new();
    cancel.cancel();
    let end = prepared.run_until_cancelled(&cancel, Arc::new(|_| {}), Box::new(|_| {}));
    let state = ItemLockFiles::new(Path::new(&format!("{}.orq", queue.display())))
        .probe("p1", "081")
        .unwrap()
        .expect("item lock file remains");
    assert!(state.held(), "cancel released the queue item lock");
    assert_eq!(
        state.holder().map(|holder| holder.pid()),
        Some(std::process::id())
    );
    assert!(matches!(end, RunEnd::Interrupted(_)));
}
