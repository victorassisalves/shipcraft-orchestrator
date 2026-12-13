//! Item 081: a run's cancel, [`Cancel`], and [`until_cancelled`], which runs a work on a thread
//! of its own and returns its result, or `Cancelled` as soon as the cancel is set. Portable
//! `std` code with no `cfg`, like the command runner.
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// How often [`until_cancelled`] reads the cancel while the work runs.
const POLL: Duration = Duration::from_millis(10);

/// The run thread's stack: the main thread's usual size on macOS and Linux (choice 6).
const STACK: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug)]
enum Flag {
    Owned(Arc<AtomicBool>),
    Watching(&'static AtomicBool),
}

/// Item 081: a run's cancel. Set once, never unset; every clone sees it.
#[derive(Clone, Debug)]
pub struct Cancel {
    flag: Flag,
}

impl Default for Cancel {
    fn default() -> Self {
        Self::new()
    }
}

impl Cancel {
    /// A cancel with a flag of its own, not set.
    pub fn new() -> Cancel {
        Cancel {
            flag: Flag::Owned(Arc::new(AtomicBool::new(false))),
        }
    }

    /// A cancel over a process-wide flag that a signal handler sets (item 055's stop flag).
    pub fn watching(flag: &'static AtomicBool) -> Cancel {
        Cancel {
            flag: Flag::Watching(flag),
        }
    }

    /// Sets the flag.
    pub fn cancel(&self) {
        self.flag().store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag().load(Ordering::SeqCst)
    }

    /// The flag itself, for item 078's `runner::Limits::cancel`.
    pub fn flag(&self) -> &AtomicBool {
        match &self.flag {
            Flag::Owned(flag) => flag,
            Flag::Watching(flag) => flag,
        }
    }
}

/// How [`until_cancelled`] ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<T> {
    Finished(T),
    Cancelled,
}

/// Runs `work` on a thread named `orq-run` and returns its result, or `Cancelled` within
/// 10 ms of the cancel (at once, starting nothing, when it is already set). A panic of `work`
/// is resumed on the calling thread; a thread that cannot start is `Err`.
pub fn until_cancelled<T, F>(cancel: &Cancel, work: F) -> std::io::Result<Outcome<T>>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let (sender, receiver) = mpsc::channel();
    let worker = thread::Builder::new()
        .name("orq-run".to_owned())
        .stack_size(STACK)
        .spawn(move || {
            // The receiver is gone only once the caller returned `Cancelled`.
            let _ = sender.send(work());
        })?;
    loop {
        let received = receiver.recv_timeout(POLL);
        // A cancel wins over a result that came at the same check (choice 6); the thread is
        // left to end or park.
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        match received {
            Ok(result) => {
                // The work has returned: the join only waits for the thread to end.
                let _ = worker.join();
                return Ok(Outcome::Finished(result));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return match worker.join() {
                    Err(payload) => std::panic::resume_unwind(payload),
                    Ok(()) => Err(std::io::Error::other("the run thread ended with no result")),
                };
            }
        }
    }
}
