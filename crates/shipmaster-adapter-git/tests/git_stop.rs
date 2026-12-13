#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{DraftTree, VcsRead, VcsWrite, Worktrees};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Barrier, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

#[test]
fn stop_is_read_at_each_call_and_parks_every_spawn_site() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let c = Case::new("055-git-stop");
    let calls = c.root.join("git.calls");
    let fake = c.script(
        "git",
        &format!("printf '%s\\n' \"$*\" >> {}\nexit 0\n", quote(&calls)),
    );
    let adapter = GitCli::with_program(&c.project, &fake).with_stop(&STOP);
    let _ = adapter.current_branch();
    assert!(calls.exists(), "unset flag must allow the program to start");
    fs::remove_file(&calls).unwrap();
    STOP.store(true, SeqCst);
    let adapter = Arc::new(adapter);
    let barrier = Arc::new(Barrier::new(6));
    let (tx, rx) = mpsc::channel();
    let project = c.project.clone();
    let mut threads = Vec::new();
    for call in [
        "current_branch",
        "create_branch",
        "commit",
        "head_at",
        "worktree_git_dir",
    ] {
        let adapter = Arc::clone(&adapter);
        let barrier = Arc::clone(&barrier);
        let tx = tx.clone();
        let project = project.clone();
        threads.push(thread::spawn(move || {
            barrier.wait();
            match call {
                "current_branch" => {
                    let _ = adapter.current_branch();
                }
                "create_branch" => {
                    let _ = adapter.create_branch("item/055-x");
                }
                "commit" => {
                    let _ = adapter.commit("m");
                }
                "head_at" => {
                    let _ = adapter.head_at(&project);
                }
                _ => {
                    let _ = adapter.worktree_git_dir(&project);
                }
            }
            let _ = tx.send(call);
        }));
    }
    barrier.wait();
    let deadline = Instant::now() + Duration::from_secs(2);
    let returned = rx.recv_timeout(Duration::from_secs(2));
    // On RED, let every returning fake finish before Case removes its folder.
    // Calls that correctly park are never joined.
    if returned.is_ok() {
        for _ in 1..5 {
            let _ = rx.recv_timeout(deadline.saturating_duration_since(Instant::now()));
        }
    }
    for thread in threads {
        if thread.is_finished() {
            thread.join().unwrap();
        }
    }
    assert_eq!(
        returned,
        Err(mpsc::RecvTimeoutError::Timeout),
        "a stopped call returned"
    );
    assert!(!calls.exists(), "a stopped call started the program");
}
