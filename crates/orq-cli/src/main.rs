//! `orq`: the command line entry point. A thin adapter over the core's
//! commands (ADR-004); it holds no behavior of its own.

use orq_adapter_agent::AgentCli;
use orq_adapter_git::GitCli;
use orq_adapter_github::GhCli;
use orq_adapter_item_files::ItemFiles;
use orq_adapter_journal::JournalFiles;
use orq_adapter_shipcraft::ShipcraftCli;
use orq_core::{
    Clock, FixPorts, GreenPorts, JournalPorts, PrPorts, ResumePorts, RunPorts, Sha, Timestamp,
    WallClock, interrupted_fix_refusal, interrupted_pr_refusal, interrupted_refusal,
};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const USAGE: &str = "orq: usage: orq run <project> <item> [--dry-run] | orq --version";
/// The branch every item starts from in 0.1 (a later item adds `--base`).
const BASE: &str = "main";
/// How long each agent session (the RED, the GREEN, or a mechanical item's one session) may run in 0.1.
const SESSION_TIMEOUT: Duration = Duration::from_secs(60 * 60);
/// The sleep between two reads of the merge wait (item 009 choice 10).
const POLL: Duration = Duration::from_secs(30);

/// The `Clock` and `WallClock` ports: a clock has no outside system, so no adapter crate
/// (item 009 choice 15).
struct SystemClock;
impl Clock for SystemClock {
    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}
impl WallClock for SystemClock {
    /// `SystemTime::now()` as Unix milliseconds; 0 before 1970.
    fn now(&self) -> Timestamp {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            });
        Timestamp::from_unix_millis(millis)
    }
}

/// The signals that interrupt `orq run` (item 008 choice 1).
const WATCHED: [i32; 3] = [SIGINT, SIGTERM, SIGHUP];
/// Set by the signal handler itself, at once: the main thread writes no result once it is set.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
/// Whoever takes it first, the watcher or the main thread, writes and exits (choice 7).
static EXIT: Mutex<()> = Mutex::new(());
/// The item's branch, once the progress line says it was created or resumed.
static BRANCH: Mutex<Option<String>> = Mutex::new(None);
/// `None` before `shipcraft pr` started; then the PR's number and url, once read.
static PR_STAGE: Mutex<Option<Option<(u64, String)>>> = Mutex::new(None);
/// The head a fix round judged, from `orq: fix started:` to `orq: fix committed at` (item 015
/// choice 16).
static FIX_ROUND: Mutex<Option<Sha>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn wait_forever() -> ! {
    loop {
        std::thread::park();
    }
}

/// How long the exit waits for its final stderr write (item 008 review round 1).
const WRITE_BOUND: Duration = Duration::from_secs(1);

/// Ends the journal's open attempt as interrupted from a thread of its own and waits at most
/// [`WRITE_BOUND`] for it: a hung disk cannot hold the exit (item 012 choice 12).
fn end_open_attempt_bounded(journal: Arc<JournalFiles>) {
    let (done, finished) = std::sync::mpsc::channel();
    let writer = std::thread::Builder::new()
        .name("orq-journal".into())
        .spawn(move || {
            journal.end_open_attempt(SystemClock.now());
            let _ = done.send(());
        });
    if writer.is_ok() {
        let _ = finished.recv_timeout(WRITE_BOUND);
    }
}

/// Writes `text` and a newline to stderr from a thread of its own and waits at most
/// [`WRITE_BOUND`] for it: a stderr that never accepts the write cannot hold the exit.
fn write_stderr_bounded(text: String) {
    let (done, finished) = std::sync::mpsc::channel();
    let writer = std::thread::Builder::new()
        .name("orq-stderr".into())
        .spawn(move || {
            let _ = writeln!(std::io::stderr(), "{text}");
            let _ = done.send(());
        });
    if writer.is_ok() {
        let _ = finished.recv_timeout(WRITE_BOUND);
    }
}

fn signal_name(signal: i32) -> &'static str {
    match signal {
        SIGINT => "SIGINT",
        SIGTERM => "SIGTERM",
        SIGHUP => "SIGHUP",
        _ => "a signal",
    }
}

/// Registers the handlers and starts the watcher, which stops the running session, ends the
/// journal's open attempt as interrupted, writes the interrupted refusal and exits with
/// 128 + the first signal's number. It never releases the run lock: the exit does (choice 5).
///
/// No handled signal is lost (item 008 review round 2): the iterator is registered before
/// the flag, so every signal that sets the flag also reaches the iterator. A signal that
/// reaches the iterator before the flag is registered is read here, on the main thread,
/// before this returns: the flag is set before the main thread can reach [`finish`].
fn watch_signals(agents: Arc<AgentCli>, journal: Arc<JournalFiles>) -> std::io::Result<()> {
    let mut signals = Signals::new(WATCHED)?;
    for signal in WATCHED {
        signal_hook::flag::register(signal, &INTERRUPTED)?;
    }
    let early = signals.pending().next();
    if early.is_some() {
        INTERRUPTED.store(true, Ordering::SeqCst);
    }
    std::thread::spawn(move || {
        // Later signals stay caught by the handlers and do nothing (choice 8).
        let Some(signal) = early.or_else(|| signals.forever().next()) else {
            wait_forever();
        };
        INTERRUPTED.store(true, Ordering::SeqCst);
        let code = 128 + signal;
        let text = catch_unwind(AssertUnwindSafe(|| {
            let session = agents.stop_session();
            end_open_attempt_bounded(journal);
            let branch = lock(&BRANCH).clone();
            let stage = lock(&PR_STAGE).clone();
            let fix = *lock(&FIX_ROUND);
            match (stage, branch.as_deref(), fix) {
                (Some(Some((n, url))), Some(branch), Some(head)) => interrupted_fix_refusal(
                    signal_name(signal),
                    branch,
                    (n, url.as_str()),
                    &head,
                    session,
                ),
                (Some(pr), Some(branch), _) => interrupted_pr_refusal(
                    signal_name(signal),
                    branch,
                    pr.as_ref().map(|(n, url)| (*n, url.as_str())),
                ),
                _ => interrupted_refusal(signal_name(signal), session, branch.as_deref(), BASE),
            }
            .to_string()
        }));
        let _exit = lock(&EXIT);
        if let Ok(text) = text {
            write_stderr_bounded(text);
        }
        std::process::exit(code);
    });
    Ok(())
}

/// The branch named by the core's progress line `orq: branch <branch> created from <base>`.
fn created_branch(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("orq: branch ")?;
    let (branch, _) = rest.split_once(" created from ")?;
    Some(branch)
}

/// The phase and the branch named by the core's progress line
/// `orq: resuming item <id> at <phase> on <branch>` (item 013 choice 12).
fn resumed_branch(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("orq: resuming item ")?;
    let (_, rest) = rest.split_once(" at ")?;
    rest.split_once(" on ")
}

/// The PR's number and url from the core's progress line `orq: pr #<n> <url> at <sha>`.
fn read_pr(line: &str) -> Option<(u64, String)> {
    let rest = line.strip_prefix("orq: pr #")?;
    let (number, rest) = rest.split_once(' ')?;
    let (url, _) = rest.rsplit_once(" at ")?;
    Some((number.parse().ok()?, url.to_owned()))
}

/// The judged head named by the core's progress line
/// `orq: fix started: <role> (<reason> round <r> of <cap>) at <head>` (item 015).
fn fix_head(line: &str) -> Option<Sha> {
    let rest = line.strip_prefix("orq: fix started: ")?;
    let (_, head) = rest.rsplit_once(" at ")?;
    Sha::parse(head)
}

/// Keeps what the watcher needs from a progress line: the branch, the PR stage, the PR, and a
/// fix round's judged head.
fn follow(line: &str) {
    if let Some(branch) = created_branch(line) {
        *lock(&BRANCH) = Some(branch.to_owned());
    } else if let Some((phase, branch)) = resumed_branch(line) {
        *lock(&BRANCH) = Some(branch.to_owned());
        if phase == "pr" {
            // The PR stage with no PR yet, as `orq: shipcraft pr started:` marks it.
            *lock(&PR_STAGE) = Some(None);
        }
    } else if line.starts_with("orq: shipcraft pr started: ") {
        // A PR the run already read stays known (item 015 choice 16).
        let mut stage = lock(&PR_STAGE);
        if !matches!(*stage, Some(Some(_))) {
            *stage = Some(None);
        }
    } else if let Some(head) = fix_head(line) {
        *lock(&FIX_ROUND) = Some(head);
    } else if line.starts_with("orq: fix committed at ") {
        *lock(&FIX_ROUND) = None;
    } else if let Some(pr) = read_pr(line) {
        *lock(&PR_STAGE) = Some(Some(pr));
    }
}

/// Writes `orq run`'s result and exits, unless a signal came first: then the watcher writes.
fn finish(result: Result<(), String>) -> ! {
    if INTERRUPTED.load(Ordering::SeqCst) {
        wait_forever();
    }
    let exit = lock(&EXIT);
    if INTERRUPTED.load(Ordering::SeqCst) {
        drop(exit);
        wait_forever();
    }
    let _ = std::io::stdout().flush();
    match result {
        Ok(()) => std::process::exit(0),
        Err(refusal) => {
            write_stderr_bounded(refusal);
            std::process::exit(1)
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn run(args: &[String]) -> ExitCode {
    let mut dry_run = false;
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--dry-run" {
            dry_run = true;
        } else if arg.starts_with('-') {
            return usage();
        } else {
            positional.push(arg.as_str());
        }
    }
    let [project, item] = positional[..] else {
        return usage();
    };
    let path = Path::new(project);
    let shipcraft = ShipcraftCli::new(path);
    let items = ItemFiles::new(path);
    if !dry_run {
        let git = GitCli::new(path);
        let gh = GhCli::new(path);
        let agents = Arc::new(AgentCli::new());
        let journal = Arc::new(JournalFiles::new());
        if let Err(error) = watch_signals(Arc::clone(&agents), Arc::clone(&journal)) {
            eprintln!(
                "{}",
                orq_core::Refusal::new(
                    "orq",
                    "signal handlers cannot be installed",
                    &error.to_string(),
                    "run orq run again; if it fails again, report the detail",
                )
            );
            return ExitCode::from(1);
        }
        let ports = RunPorts::new(
            &shipcraft, &shipcraft, &shipcraft, &items, &git, &git, &*agents,
        );
        let green = GreenPorts::new(&ports, &git);
        let pr = PrPorts::new(&green, &shipcraft, &gh, &SystemClock);
        let journaled = JournalPorts::new(&pr, &git, &*journal, &*journal, &SystemClock);
        let resume = ResumePorts::new(&journaled, &*agents);
        let ports = FixPorts::new(&resume, &shipcraft, &gh, &git);
        let mut progress = |line: &str| {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{line}");
            let _ = stdout.flush();
            drop(stdout);
            follow(line);
        };
        let result = orq_core::run_with_fixes(
            project,
            item,
            BASE,
            SESSION_TIMEOUT,
            POLL,
            &ports,
            &mut progress,
        );
        finish(result.map(|_| ()).map_err(|refusal| refusal.to_string()));
    }
    match orq_core::dry_run(project, item, &shipcraft, &items) {
        Ok(plan) => {
            println!("{plan}");
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("{refusal}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") if args.len() == 1 => {
            println!("orq {}", env!("ORQ_VERSION"));
            ExitCode::SUCCESS
        }
        Some("run") => run(&args[1..]),
        _ => usage(),
    }
}
