//! Item 078: the one command runner for git, gh and shipcraft. Portable code with no `cfg`:
//! each call gets a deadline and an optional cancel. The child stays in the caller's process
//! group; on a deadline or a cancel the runner stops the child itself (SIGTERM through
//! [`crate::signal_process`], then `Child::kill` after a grace), never a group, and never a
//! child it has already reaped (ADR-011's command runner amendment).

use crate::{GroupSignal, signal_process};
use std::{
    io::{self, Read, Write},
    process::{Child, ChildStderr, ChildStdout, Command, ExitStatus, Output, Stdio},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

/// Item 101: each output keeps at most its first and its last 8 MiB; the bytes between
/// are read and dropped, and [`cut_marker`] stands in their place.
pub const OUTPUT_KEEP: usize = 8 * 1024 * 1024;

/// Item 101: `"\n[orq: <cut> bytes cut]\n"`, between the kept head and tail.
pub fn cut_marker(_cut: u64) -> String {
    String::new()
}

/// 5 minutes.
pub const SHORT_DEADLINE: Duration = Duration::from_secs(5 * 60);
/// 60 minutes.
pub const LONG_DEADLINE: Duration = Duration::from_secs(60 * 60);

/// How often the runner looks at the child, the pipes and the cancel.
const POLL: Duration = Duration::from_millis(10);
/// How long a child has to exit after SIGTERM before it is killed.
const TERM_GRACE: Duration = Duration::from_secs(3);
/// How long the pipes' threads have to finish once the child is stopped.
const PIPE_GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug)]
pub struct Limits<'a> {
    /// From the spawn to the end of both pipes.
    pub deadline: Duration,
    /// Once set, the call starts nothing or stops what it started.
    pub cancel: Option<&'a AtomicBool>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    Exited(Output),
    DeadlinePassed { stdout: Vec<u8>, stderr: Vec<u8> },
    Cancelled,
}

/// One pipe read to its end on its own thread; the bytes so far stay readable.
struct Pipe {
    bytes: Arc<Mutex<Vec<u8>>>,
    done: Arc<AtomicBool>,
}

impl Pipe {
    fn read<R: Read + Send + 'static>(source: Option<R>) -> Pipe {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let done = Arc::new(AtomicBool::new(false));
        match source {
            None => done.store(true, Ordering::SeqCst),
            Some(mut source) => {
                let (into, finished) = (Arc::clone(&bytes), Arc::clone(&done));
                thread::spawn(move || {
                    let mut chunk = [0u8; 64 * 1024];
                    loop {
                        match source.read(&mut chunk) {
                            Ok(0) => break,
                            Ok(n) => into
                                .lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .extend_from_slice(&chunk[..n]),
                            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                            Err(_) => break,
                        }
                    }
                    finished.store(true, Ordering::SeqCst);
                });
            }
        }
        Pipe { bytes, done }
    }

    fn done(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }

    fn take(&self) -> Vec<u8> {
        std::mem::take(&mut *self.bytes.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

/// Runs `command` with `input` (or `/dev/null`) on its standard input and both outputs
/// piped, until it ends, its deadline passes or its cancel is set. A spawn error is `Err`
/// with its kind kept.
pub fn run(command: &mut Command, input: Option<&[u8]>, limits: Limits<'_>) -> io::Result<Ended> {
    if cancelled(limits.cancel) {
        return Ok(Ended::Cancelled);
    }
    command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let start = Instant::now();
    // The writer counts as a third pipe: the call is over only once it has finished. A child
    // that exits before reading all of it closes the pipe and the write fails at once (its
    // exit tells what happened); a descendant that keeps stdin open and never reads holds
    // the writer until the deadline or the cancel, like a grandchild holding stdout. The
    // runner never joins it, so a blocked writer is left behind, never waited for.
    let written = Arc::new(AtomicBool::new(true));
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        let input = input.to_vec();
        written.store(false, Ordering::SeqCst);
        let finished = Arc::clone(&written);
        thread::spawn(move || {
            let _ = stdin.write_all(&input);
            drop(stdin);
            finished.store(true, Ordering::SeqCst);
        });
    }
    let stdout = Pipe::read::<ChildStdout>(child.stdout.take());
    let stderr = Pipe::read::<ChildStderr>(child.stderr.take());
    let mut status: Option<ExitStatus> = None;
    loop {
        if status.is_none() {
            match child.try_wait() {
                Ok(found) => status = found,
                Err(e) => {
                    stop(&mut child, false, &stdout, &stderr);
                    return Err(e);
                }
            }
        }
        // Read before the completion check, so a child that exits by itself in the same
        // poll in which the deadline passes is `DeadlinePassed` (item 078, L4).
        let passed = start.elapsed() >= limits.deadline;
        if !passed
            && let Some(status) = status
            && stdout.done()
            && stderr.done()
            && written.load(Ordering::SeqCst)
        {
            return Ok(Ended::Exited(Output {
                status,
                stdout: stdout.take(),
                stderr: stderr.take(),
            }));
        }
        if cancelled(limits.cancel) {
            stop(&mut child, status.is_some(), &stdout, &stderr);
            return Ok(Ended::Cancelled);
        }
        if passed {
            stop(&mut child, status.is_some(), &stdout, &stderr);
            return Ok(Ended::DeadlinePassed {
                stdout: stdout.take(),
                stderr: stderr.take(),
            });
        }
        thread::sleep(POLL);
    }
}

/// Stops the child: SIGTERM, up to [`TERM_GRACE`] for it to exit, then `Child::kill`. A
/// child already reaped gets nothing, since its pid may name another process by now. Then
/// up to [`PIPE_GRACE`] for the pipes' threads; one still blocked on a pipe a grandchild
/// holds is left behind.
fn stop(child: &mut Child, reaped: bool, stdout: &Pipe, stderr: &Pipe) {
    if !reaped {
        let _ = signal_process(GroupSignal::Term, child.id());
        let until = Instant::now() + TERM_GRACE;
        let mut exited = false;
        while Instant::now() < until {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => {
                    exited = true;
                    break;
                }
                Ok(None) => thread::sleep(POLL),
            }
        }
        if !exited {
            let _ = child.kill();
        }
        let _ = child.wait();
    }
    let until = Instant::now() + PIPE_GRACE;
    while !(stdout.done() && stderr.done()) && Instant::now() < until {
        thread::sleep(POLL);
    }
}

/// `timed out after <seconds> s`, then `: ` and the last line of stderr that is not blank
/// (stdout's when stderr has none), trimmed, every control character but tab dropped.
pub fn deadline_detail(deadline: Duration, stdout: &[u8], stderr: &[u8]) -> String {
    let how = format!("timed out after {} s", deadline.as_secs());
    let last = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .rev()
            .map(|line| {
                line.chars()
                    .filter(|c| *c == '\t' || !c.is_control())
                    .collect::<String>()
                    .trim()
                    .to_owned()
            })
            .find(|line| !line.is_empty())
    };
    match last(stderr).or_else(|| last(stdout)) {
        Some(line) => format!("{how}: {line}"),
        None => how,
    }
}
