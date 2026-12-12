//! `orq`: the command line entry point (ADR-004). `main` decodes argv and dispatches
//! `--version`, `run`, `report`, `status`, `queue`, `pending` (in `pending.rs`) and
//! `answer` (in `answer.rs`); anything else prints the usage line and exits 2.
//!
//! It is not yet the thin adapter ADR-004 asks for. Besides reading argv and printing,
//! it wires the adapters to the core's ports for each command, implements some ports
//! itself (`SystemClock`, `Checkout`, `GitBaseFetch`, `GatheredFacts`, `SignalStop`),
//! builds the `orq-status`, `orq-report` and `orq-error` documents, checks the
//! `ORQ_SESSION`, `--notify` and `--queue` refusals, and watches SIGINT, SIGTERM and
//! SIGHUP, keeping a run's state for the interrupt refusals by reading its progress
//! lines. ADR-012 plans to move the wiring, the documents and the rules to `orq-app`.
#![forbid(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    reason = "write through say or show, which ignore a failed write (item 063)"
)]
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]
#![cfg_attr(
    not(unix),
    allow(
        dead_code,
        unused_imports,
        reason = "the signal watch is Unix-only until ADR-011 stage 2 (item 091)"
    )
)]

use orq_adapter_agent::{AgentCli, ChildProcesses, DraftCli, SESSION_MARKER};
use orq_adapter_git::GitCli;
use orq_adapter_github::GhCli;
use orq_adapter_item_files::{ItemFiles, QueueFile};
use orq_adapter_journal::{AnswerFiles, ItemLockFiles, JournalFiles, QueueLockFile, SlotFiles};
use orq_adapter_notify::CommandNotifier;
use orq_adapter_shipcraft::ShipcraftCli;
use orq_core::{
    AgentRunner, Areas, AttemptEnd, AttemptNumbers, AttemptResult, AttemptStart, Caps, CheckoutRun,
    Clock, DraftRunner, FixPorts, GreenPorts, ItemCheckout, ItemLockGuard, ItemNumbers, ItemRun,
    ItemSource, JournalPorts, NOT_MEASURED, Numbers, OUTSIDE_EFFORT, OutsideWaitStart,
    OutsideWaits, PrPorts, QueueSource, QueueSpec, Refusal, ResumePorts, RunPorts, Sha,
    ShipcraftPr, SlotPorts, SlottedAgents, SlottedDraft, SlottedPr, Sums, Timestamp, Tokens,
    WallClock, WorktreePorts, interrupted_fix_refusal, interrupted_pr_refusal, interrupted_refusal,
    interrupted_repair_refusal, outside_median, take_item_lock_now,
};
use orq_core::{
    ItemHolder, ItemStatus, JournalRow, Phase, ProjectView, QueueEntry, STATUS_SCHEMA,
    STATUS_VERSION, SlotKind, SlotProbe, SlotState, StatusPorts, StatusView, gather_project,
    gather_unlisted, pending_waits, status_view, status_view_locks_unlisted,
};
use orq_core::{
    ItemLockList, QueueFacts, QueueFactsRead, QueuePorts, QueueStop, queue_facts_of, queue_loop,
    queue_session_refusal, run_session_refusal,
};
use orq_core::{PendingAnswer, PendingAnswerStore, PendingChoice};
use serde_json::{Map, Value, json};
#[cfg(unix)]
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
#[cfg(unix)]
use signal_hook::iterator::Signals;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

mod answer;
mod argv;
mod pending;

const USAGE: &str = "orq: usage: orq run <project> <item> [--dry-run] | orq --version";
/// `orq report`'s own usage line (item 019); `USAGE` stays as it is.
const REPORT_USAGE: &str = "orq: usage: orq report <project> [<item>] [--json]";
/// `orq status`'s own usage line (item 028); `USAGE` stays as it is.
const STATUS_USAGE: &str = "orq: usage: orq status <file> [--json]";
/// `orq queue`'s own usage line (item 030); `USAGE` stays as it is.
const QUEUE_USAGE: &str = "orq: usage: orq queue <file> [--once]";
/// The branch every item starts from in 0.1 (a later item adds `--base`).
const BASE: &str = orq_core::BASE_BRANCH;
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
#[cfg(unix)]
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
/// Item 038: a wrong-test repair under way, from the set-aside line until `orq: restored: stash `
/// or `orq: green started: `: orq's stash (`None`: nothing recorded), the kept report, and the
/// repair commit once `orq: red repaired` was printed.
static REPAIR: Mutex<Option<Repair>> = Mutex::new(None);
/// What the watcher keeps of a repair (item 038).
#[derive(Clone)]
struct Repair {
    stash: Option<Sha>,
    report: String,
    repaired: Option<Sha>,
}
/// With `--worktree` only: the project and the item as given (item 017).
static WORKTREE_RUN: Mutex<Option<(String, String)>> = Mutex::new(None);
/// With `--worktree`: the worktree and its branch, from `orq: worktree <W> created for <B>` or
/// `reused for <B>` until `orq: worktree <W> removed` (item 017).
static WORKTREE: Mutex<Option<(String, String)>> = Mutex::new(None);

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

/// Writes `text` and a newline to stdout from a thread of its own, under stdout's lock, and
/// waits at most [`WRITE_BOUND`] for it.
fn write_stdout_bounded(text: String) {
    let (done, finished) = std::sync::mpsc::channel();
    let writer = std::thread::Builder::new()
        .name("orq-stdout".into())
        .spawn(move || {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{text}");
            let _ = stdout.flush();
            let _ = done.send(());
        });
    if writer.is_ok() {
        let _ = finished.recv_timeout(WRITE_BOUND);
    }
}

#[cfg(unix)]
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
/// With `--notify`, the watcher also stops a running notify program (item 020).
/// With `--draft`, the watcher stops the draft session first (item 049).
#[cfg(unix)]
fn watch_signals(
    agents: Arc<AgentCli>,
    draft: Option<Arc<DraftCli>>,
    journal: Arc<JournalFiles>,
    notifier: Option<CommandNotifier>,
) -> std::io::Result<()> {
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
            if let Some(draft) = &draft {
                orq_core::DraftRunner::stop(draft.as_ref());
            }
            let session = agents.stop_session();
            if let Some(notifier) = &notifier {
                notifier.stop();
            }
            end_open_attempt_bounded(journal);
            let branch = lock(&BRANCH).clone();
            let repair = lock(&REPAIR).clone();
            let stage = lock(&PR_STAGE).clone();
            let fix = *lock(&FIX_ROUND);
            if let (Some(repair), Some(branch)) = (repair, branch.as_deref()) {
                return interrupted_repair_refusal(
                    signal_name(signal),
                    session,
                    branch,
                    repair.stash,
                    repair.repaired,
                    &repair.report,
                )
                .to_string();
            }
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
        if let Some(line) = worktree_kept() {
            write_stdout_bounded(line);
        }
        if let Ok(text) = text {
            write_stderr_bounded(text);
        }
        std::process::exit(code);
    });
    Ok(())
}

/// The control characters (but tab) dropped, as the core's lines drop them.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\t' || !c.is_control())
        .collect()
}

/// With `--worktree`, while the worktree is kept: the line the watcher writes before its
/// refusal (item 017, "The command line").
fn worktree_kept() -> Option<String> {
    let (project, item) = lock(&WORKTREE_RUN).clone()?;
    let (w, b) = lock(&WORKTREE).clone()?;
    let (project, item) = (clean(&project), clean(&item));
    Some(format!(
        "orq: worktree {w} kept for {b}; run the Next line's commands in {w}, not in {project} (there, git stash and git reset act on your own work), then go on with orq run {project} {item} --worktree"
    ))
}

/// The worktree and branch named by `orq: worktree <W> created for <B>` (with or without
/// ` from <base>`) or `orq: worktree <W> reused for <B>`.
fn worktree_made(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("orq: worktree ")?;
    if let Some((w, b)) = rest.rsplit_once(" created for ") {
        return Some((w, b.split_once(" from ").map_or(b, |(b, _)| b)));
    }
    rest.rsplit_once(" reused for ")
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

/// Item 038: the repair state from `orq: set aside: stash <S>; report kept at <P>` or
/// `orq: set aside: nothing to stash; report kept at <P>`; `None` for any other line, and for
/// a stash that is not a commit id.
fn set_aside(line: &str) -> Option<Repair> {
    let rest = line.strip_prefix("orq: set aside: ")?;
    let (stash, report) = match rest.strip_prefix("nothing to stash; report kept at ") {
        Some(report) => (None, report),
        None => {
            let rest = rest.strip_prefix("stash ")?;
            let (stash, report) = rest.split_once("; report kept at ")?;
            (Some(Sha::parse(stash)?), report)
        }
    };
    Some(Repair {
        stash,
        report: report.to_owned(),
        repaired: None,
    })
}

/// Item 038: keeps or forgets the repair state; true when `line` was one of the repair's.
fn follow_repair(line: &str) -> bool {
    let mut repair = lock(&REPAIR);
    if line.starts_with("orq: set aside: ") {
        *repair = set_aside(line);
        return true;
    }
    if line.starts_with("orq: restored: stash ") || line.starts_with("orq: green started: ") {
        *repair = None;
        return false;
    }
    if let Some(kept) = repair.as_mut()
        && let Some(rest) = line.strip_prefix("orq: red repaired: lock ")
    {
        if let Some((_, head)) = rest.rsplit_once(" at ")
            && let Some(head) = Sha::parse(head)
        {
            kept.repaired = Some(head);
        }
        return true;
    }
    false
}

/// Keeps what the watcher needs from a progress line: the repair, the branch, the PR stage,
/// the PR, and a fix round's judged head.
fn follow(line: &str) {
    follow_worktree(line);
    if follow_repair(line) {
        return;
    }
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

/// Keeps or forgets the worktree and its branch (item 017).
fn follow_worktree(line: &str) {
    let mut worktree = lock(&WORKTREE);
    if let Some((w, _)) = worktree.as_ref()
        && line.starts_with(&format!("orq: worktree {w} removed"))
    {
        *worktree = None;
    } else if let Some((w, b)) = worktree_made(line) {
        *worktree = Some((w.to_owned(), b.to_owned()));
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

/// What `orq run`'s flags give `run_with_fixes` (items 018 and 020).
struct Settings<'a> {
    pack: bool,
    caps: Caps,
    merge_wait: Option<u32>,
    notifier: Option<&'a CommandNotifier>,
    /// With `--queue`: the slots and the queue file they belong to (item 026).
    queue: Option<&'a QueueRun>,
    /// Item 036: the `ORQ_SESSION` value `shipcraft pr` gets, the one `AgentCli` carries.
    session: &'a str,
    /// Item 049: with `--draft`, the draft session's runner.
    draft: Option<&'a DraftCli>,
}

/// What `orq run --queue=<file>` read and built before the run (item 026).
struct QueueRun {
    spec: QueueSpec,
    slots: SlotFiles,
}

/// The slot decorators' notice sink: a line on stdout under its lock, unless a signal came.
fn slot_notice(line: &str) {
    let mut stdout = std::io::stdout().lock();
    if INTERRUPTED.load(Ordering::SeqCst) {
        return;
    }
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
}

/// `run_with_fixes` in the checkout `dir`, with today's ports on that path and the shared
/// agent runner and journal; with `pack`, every session gets a context pack read from that
/// checkout and kept by the journal (item 018); the caps, the merge-wait limit and the
/// notifier the flags gave (item 020). With `--queue`, each agent session and each
/// `shipcraft pr` call takes its slots first (item 026).
/// `orq run`'s progress line: written to stdout under its lock, then kept by `follow`.
/// Item 055: once the signal came, the line is not written; stdout's lock is released, the
/// line still goes to `follow` (it reports a step already done), and the thread parks for
/// good, so the watcher's lines are the last ones and it ends the process.
fn progress_line(line: &str) {
    let mut stdout = std::io::stdout().lock();
    if INTERRUPTED.load(Ordering::SeqCst) {
        drop(stdout);
        follow(line);
        wait_forever();
    }
    let _ = writeln!(stdout, "{line}");
    let _ = stdout.flush();
    drop(stdout);
    follow(line);
}

fn run_item(
    dir: &str,
    item: &str,
    base: &str,
    agents: &AgentCli,
    journal: &JournalFiles,
    settings: &Settings<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    let path = Path::new(dir);
    // Item 055: after the signal, no git, gh or shipcraft starts; the call parks.
    let shipcraft = ShipcraftCli::new(path)
        .with_session_marker(SESSION_MARKER, settings.session)
        .with_stop(&INTERRUPTED);
    let items = ItemFiles::new(path);
    let git = GitCli::new(path).with_stop(&INTERRUPTED);
    let gh = GhCli::new(path).with_stop(&INTERRUPTED);
    let slot_ports = settings.queue.map(|queue| {
        SlotPorts::new(
            &queue.slots,
            queue.spec.limits(),
            queue.spec.file(),
            &git,
            &SystemClock,
            &slot_notice,
        )
    });
    let slotted_agents = slot_ports
        .as_ref()
        .map(|slot_ports| SlottedAgents::new(agents, slot_ports));
    let slotted_pr = slot_ports
        .as_ref()
        .map(|slot_ports| SlottedPr::new(&shipcraft, slot_ports));
    let session_runner: &dyn AgentRunner = match &slotted_agents {
        Some(slotted) => slotted,
        None => agents,
    };
    let pr_runner: &dyn ShipcraftPr = match &slotted_pr {
        Some(slotted) => slotted,
        None => &shipcraft,
    };
    let ports = RunPorts::new(
        &shipcraft,
        &shipcraft,
        &shipcraft,
        &items,
        &git,
        &git,
        session_runner,
    );
    // Item 050: under `--queue`, the draft holds a session slot of its own.
    let slotted_draft = match (settings.draft, &slot_ports) {
        (Some(draft), Some(slot_ports)) => Some(SlottedDraft::new(draft, slot_ports)),
        _ => None,
    };
    let draft_runner: Option<&dyn DraftRunner> = match (&slotted_draft, settings.draft) {
        (Some(slotted), _) => Some(slotted),
        (None, Some(draft)) => Some(draft),
        (None, None) => None,
    };
    let mut green = GreenPorts::new(&ports, &git).with_check(&shipcraft);
    if let Some(draft) = draft_runner {
        green = green.with_draft(draft, &git, &shipcraft);
    }
    let pr = PrPorts::new(&green, pr_runner, &gh, &SystemClock);
    let journaled = JournalPorts::new(&pr, &git, journal, journal, &SystemClock);
    let resume = ResumePorts::new(&journaled, agents);
    // Item 037: a GREEN may report a wrong test, and orq runs the repair.
    let mut ports = FixPorts::new(&resume, &shipcraft, &gh, &git)
        .with_caps(settings.caps)
        .with_repairs(&items, journal, &git, &shipcraft)
        .with_draft_rows(journal);
    if settings.pack {
        ports = ports.with_packs(&items, journal);
    }
    if let Some(minutes) = settings.merge_wait {
        ports = ports.with_merge_wait(minutes);
    }
    if let Some(notifier) = settings.notifier {
        ports = ports.with_notifier(notifier);
    }
    orq_core::run_with_fixes(dir, item, base, SESSION_TIMEOUT, POLL, &ports, progress)
}

/// The `ItemCheckout` port of `orq run --worktree`: `run_with_fixes` in the checkout the core
/// picked. After a signal, the watcher writes and exits: nothing after the inner run may
/// remove the worktree or write a line (item 017).
struct Checkout<'a> {
    agents: &'a AgentCli,
    journal: &'a JournalFiles,
    settings: &'a Settings<'a>,
}
impl ItemCheckout for Checkout<'_> {
    fn run(&self, run: &CheckoutRun, progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal> {
        let result = run_item(
            run.dir(),
            run.item(),
            run.base(),
            self.agents,
            self.journal,
            self.settings,
            progress,
        );
        if INTERRUPTED.load(Ordering::SeqCst) {
            wait_forever();
        }
        result
    }
}

fn usage() -> ExitCode {
    say(USAGE);
    ExitCode::from(2)
}

/// `--ci-cap` and `--review-cap`: exactly one ASCII digit from 1 to 5 (item 020).
fn cap_value(text: &str) -> Option<u8> {
    match text.as_bytes() {
        [digit @ b'1'..=b'5'] => Some(digit - b'0'),
        _ => None,
    }
}

/// Stores a flag's value once; a second one, or a bad one, is a usage error.
fn once<T>(slot: &mut Option<T>, value: Option<T>) -> Result<(), ()> {
    match (slot.is_some(), value) {
        (false, Some(value)) => {
            *slot = Some(value);
            Ok(())
        }
        _ => Err(()),
    }
}

/// The `Next:` line of every `--notify` refusal (items 020 and 070).
const NOTIFY_NEXT: &str = "give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out";

/// `--notify`'s program as `CommandNotifier::new` judges it, or its refusal (items 020 and
/// 070); `command` names the orq command in a `Missing` detail.
fn notify_program(command: &str, path: &str) -> Result<CommandNotifier, Refusal> {
    CommandNotifier::new(Path::new(path)).map_err(|error| {
        let detail = match error {
            orq_core::ToolError::Failed { detail, .. } => detail,
            orq_core::ToolError::Missing { program } => {
                format!("{command} starts {program} and could not find it")
            }
            orq_core::ToolError::Refused(refusal) => {
                refusal.text().lines().next().unwrap_or_default().to_owned()
            }
            _ => format!("{path} cannot be run"),
        };
        Refusal::new(
            "orq",
            "--notify names no program orq can run",
            &clean(&detail),
            NOTIFY_NEXT,
        )
    })
}

/// `--notify`'s notifier, or its refusals (item 020).
fn notify_refusal(project: &str, path: &str) -> Result<CommandNotifier, Refusal> {
    let notifier = notify_program("orq run", path)?;
    if let Ok(canonical) = std::fs::canonicalize(project) {
        // `<project>.orq` as written and as resolved: a link there must not hide its target.
        let mut folders = vec![canonical.clone()];
        for base in [Path::new(project), canonical.as_path()] {
            let mut orq = base.as_os_str().to_owned();
            orq.push(".orq");
            let orq = std::path::PathBuf::from(orq);
            if let Ok(resolved) = std::fs::canonicalize(&orq) {
                folders.push(resolved);
            }
            folders.push(orq);
        }
        let q = notifier.program();
        for folder in folders {
            if q.starts_with(&folder) {
                let f = clean(&folder.display().to_string());
                return Err(Refusal::new(
                    "orq",
                    &format!("--notify names a program inside {f}"),
                    &format!(
                        "{} is inside {f}, which the agent sessions of orq run can write; orq would run what a session wrote, with orq's rights",
                        clean(&q.display().to_string())
                    ),
                    NOTIFY_NEXT,
                ));
            }
        }
    }
    Ok(notifier)
}

/// An item id as item 024 reads it: 1 to 40 bytes of `a` to `z`, `0` to `9` and `_`, the
/// first a letter or a digit.
fn is_item_id(item: &str) -> bool {
    let bytes = item.as_bytes();
    (1..=40).contains(&bytes.len())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
        && bytes[0] != b'_'
}

/// `--queue=<file>`'s checks before the run (item 026): the queue file, the project, its path
/// and the slot folder. Returns the queue file's spec, the matched project's name (item 027)
/// and the project's canonical path.
fn queue_refusal(
    project: &str,
    file: &str,
) -> Result<(QueueSpec, String, std::path::PathBuf), Refusal> {
    let show = |path: &Path| path.display().to_string().escape_debug().to_string();
    let spec = QueueFile::new()
        .read(Path::new(file))
        .map_err(|refused| refused.refusal().clone())?;
    let f = show(spec.file());
    let shown = project.escape_debug().to_string();
    let canonical =
        std::fs::canonicalize(project).unwrap_or_else(|_| std::path::PathBuf::from(project));
    let c = show(&canonical);
    let listed = spec
        .projects()
        .iter()
        .find(|listed| listed.path() == Some(canonical.as_path()))
        .map(|listed| listed.name().to_owned());
    let Some(name) = listed else {
        return Err(Refusal::new(
            "orq",
            &format!("project {shown} is not listed in queue file {f}"),
            &format!(
                "orq run --queue takes its slots for a project of the queue file, and no project in {f} has the path {c}"
            ),
            &format!("add the project to [projects] in {f}, or run orq run without --queue"),
        ));
    };
    if canonical.to_string_lossy().chars().any(char::is_control) {
        return Err(Refusal::new(
            "orq",
            &format!("project {shown} cannot take slots"),
            &format!("its path {c} holds a control character, which a slot file cannot record"),
            "move the project to a path without control characters, or run orq run without --queue",
        ));
    }
    let folder = spec.folder();
    let d = show(&folder);
    let why = {
        match orq_platform::create_private_dir(&folder) {
            Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
                Some(format!("cannot create {d}: {error}"))
            }
            _ => match std::fs::symlink_metadata(&folder) {
                Ok(meta) if meta.file_type().is_symlink() => Some(format!("{d} is a symlink")),
                Ok(meta) if meta.is_dir() => None,
                Ok(_) => Some(format!("{d} is not a folder")),
                Err(error) => Some(format!("cannot read {d}: {error}")),
            },
        }
    };
    if let Some(why) = why {
        return Err(Refusal::new(
            "orq",
            &format!("queue folder {d} cannot be used"),
            &why,
            &format!("make {d} a folder orq can write, or run orq run without --queue"),
        ));
    }
    Ok((spec, name, canonical))
}

/// Item 027: takes the item lock of a `--queue` run. The areas come from the item file the
/// run's sessions will read: with `--worktree`, the item's worktree `<P>.orq/item-<item>` when
/// that folder exists, else the project. An item file that cannot be loaded records `*`.
fn item_lock(
    spec: &QueueSpec,
    name: &str,
    canonical: &Path,
    project: &str,
    item: &str,
    worktree: bool,
) -> Result<ItemLockGuard, Refusal> {
    let mut folder = canonical.as_os_str().to_owned();
    folder.push(".orq");
    let kept = std::path::PathBuf::from(folder).join(format!("item-{item}"));
    let load = |dir: &Path| {
        ItemFiles::new(dir)
            .load(item)
            .map(|spec| spec.areas().clone())
            .unwrap_or_else(|_| Areas::whole())
    };
    let areas = if !worktree {
        load(Path::new(project))
    } else if kept.is_dir() {
        load(&kept)
    } else {
        // Item 035: a fresh worktree starts from the item's branch when it exists, else
        // from `BASE` (item 017): its sessions read that commit's item file.
        let files = ItemFiles::new(Path::new(project));
        let git = GitCli::new(Path::new(project));
        orq_core::start_areas(&files, &git, &git, &files, item, BASE)
    };
    take_item_lock_now(
        &ItemLockFiles::new(&spec.folder()),
        &SystemClock,
        &SystemClock,
        name,
        item,
        &areas,
    )
}

/// Item 052: `orq run --queue`'s discovery card gate. `None` when the project in the queue
/// file is not gated, the start is not fresh, or the card is complete.
fn card_gate_refusal(
    spec: &QueueSpec,
    name: &str,
    project: &str,
    item: &str,
    worktree: bool,
) -> Option<Refusal> {
    let gated = spec
        .projects()
        .iter()
        .any(|listed| listed.name() == name && listed.card_gate());
    if !gated {
        return None;
    }
    let files = ItemFiles::new(Path::new(project));
    let git = GitCli::new(Path::new(project));
    let base = worktree.then_some(BASE);
    let start = orq_core::start_spec(&files, &git, &git, &files, item, base)?;
    orq_core::card_refusal(&start, name, spec.file())
}

/// Item 049: `--draft`'s refusal before the run, on a project whose `.shipcraft.toml` does
/// not set `[roles] green_start = "beside-red"` (item 050: `--queue` runs it too).
fn draft_refusal(draft: bool, project: &str, shipcraft: &ShipcraftCli) -> Option<Refusal> {
    if !draft {
        return None;
    }
    let p: String = project.chars().filter(|c| !c.is_control()).collect();
    let why = match shipcraft.draft_allowed() {
        Ok(true) => return None,
        Ok(false) => format!(
            "{p}/.shipcraft.toml does not set [roles] green_start = \"beside-red\", so the AGENTS.md block does not let a GREEN start beside the RED"
        ),
        Err(orq_core::ToolError::Failed { detail, .. }) => clean(&detail),
        Err(other) => clean(&format!("{other:?}")),
    };
    Some(Refusal::new(
        "orq",
        &format!("--draft needs Shipcraft's [roles] green_start = \"beside-red\" in {p}"),
        &why,
        "set [roles] green_start = \"beside-red\" in .shipcraft.toml on the base branch, run shipcraft init (Shipcraft 2.98.0 or later) and commit what it rewrites, or run orq run again without --draft",
    ))
}

fn run(args: &[String]) -> ExitCode {
    let mut dry_run = false;
    let mut worktree = false;
    let mut pack = false;
    let mut draft = false;
    let (mut ci_cap, mut review_cap) = (None, None);
    let (mut merge_wait, mut notify, mut queue) = (None, None, None);
    let mut positional = Vec::new();
    for arg in args {
        let flag = if arg == "--dry-run" {
            dry_run = true;
            Ok(())
        } else if arg == "--worktree" {
            worktree = true;
            Ok(())
        } else if arg == "--pack" {
            pack = true;
            Ok(())
        } else if arg == "--draft" {
            draft = true;
            Ok(())
        } else if let Some(value) = arg.strip_prefix("--ci-cap=") {
            once(&mut ci_cap, cap_value(value))
        } else if let Some(value) = arg.strip_prefix("--review-cap=") {
            once(&mut review_cap, cap_value(value))
        } else if let Some(value) = arg.strip_prefix("--merge-wait=") {
            once(&mut merge_wait, orq_core::merge_wait_minutes(value))
        } else if let Some(value) = arg.strip_prefix("--notify=") {
            let path = Some(value).filter(|path| path.starts_with('/'));
            once(&mut notify, path)
        } else if let Some(value) = arg.strip_prefix("--queue=") {
            once(&mut queue, Some(value).filter(|file| !file.is_empty()))
        } else if arg.starts_with('-') {
            Err(())
        } else {
            positional.push(arg.as_str());
            Ok(())
        };
        if flag.is_err() {
            return usage();
        }
    }
    let [project, item] = positional[..] else {
        return usage();
    };
    if queue.is_some() && !is_item_id(item) {
        return usage();
    }
    let path = Path::new(project);
    let shipcraft = ShipcraftCli::new(path);
    let items = ItemFiles::new(path);
    if !dry_run {
        // Item 073: a write run is refused inside an agent session that orq started.
        if std::env::var_os(SESSION_MARKER).is_some() {
            say(run_session_refusal(SESSION_MARKER));
            return ExitCode::from(1);
        }
        // Item 049: `--draft` is refused without the project's opt-in, before anything else of
        // the run (item 050: with `--queue` too, before its checks).
        if let Some(refusal) = draft_refusal(draft, project, &shipcraft) {
            say(refusal);
            return ExitCode::from(1);
        }
        // Item 026: the `--queue` checks come first, then item 020's notify program, before
        // anything else of the run.
        let checked = match queue.map(|file| queue_refusal(project, file)).transpose() {
            Ok(checked) => checked,
            Err(refusal) => {
                say(refusal);
                return ExitCode::from(1);
            }
        };
        let notifier = match notify.map(|path| notify_refusal(project, path)).transpose() {
            Ok(notifier) => notifier,
            Err(refusal) => {
                say(refusal);
                return ExitCode::from(1);
            }
        };
        // Item 052: a gated project's fresh item starts only with a complete discovery card,
        // read from the file its sessions will read; checked before the item lock.
        if let Some(refusal) = checked
            .as_ref()
            .and_then(|(spec, name, _)| card_gate_refusal(spec, name, project, item, worktree))
        {
            say(refusal);
            return ExitCode::from(1);
        }
        // Item 027: right after those checks, a `--queue` run takes its item lock. The guard
        // is never dropped: its open file keeps the lock until the process exits, however it
        // exits, and the text stays.
        if let Some((spec, name, canonical)) = &checked {
            match item_lock(spec, name, canonical, project, item, worktree) {
                Ok(guard) => std::mem::forget(guard),
                Err(refusal) => {
                    say(refusal);
                    return ExitCode::from(1);
                }
            }
        }
        let spec = checked.map(|(spec, _, _)| spec);
        // Item 029: every session gets `ORQ_SESSION=<item id>`.
        let session_item = items
            .load(item)
            .map(|spec| spec.id().to_owned())
            .unwrap_or_else(|_| item.to_owned());
        let agents = Arc::new(AgentCli::new().with_item(&session_item));
        let draft_runner =
            draft.then(|| Arc::new(DraftCli::new(AgentCli::new().with_item(&session_item))));
        let queue_run = spec.map(|spec| QueueRun {
            slots: SlotFiles::new(&spec.folder(), Arc::clone(&agents) as _),
            spec,
        });
        let settings = Settings {
            pack,
            caps: Caps {
                ci: ci_cap.unwrap_or(orq_core::DEFAULT_CAPS.ci),
                review: review_cap.unwrap_or(orq_core::DEFAULT_CAPS.review),
            },
            merge_wait,
            notifier: notifier.as_ref(),
            queue: queue_run.as_ref(),
            session: &session_item,
            draft: draft_runner.as_deref(),
        };
        let journal = Arc::new(JournalFiles::new());
        let watched = watch_signals(
            Arc::clone(&agents),
            draft_runner.clone(),
            Arc::clone(&journal),
            notifier.clone(),
        );
        if let Err(error) = watched {
            say(orq_core::Refusal::new(
                "orq",
                "signal handlers cannot be installed",
                &error.to_string(),
                "run orq run again; if it fails again, report the detail",
            ));
            return ExitCode::from(1);
        }
        let result = if worktree {
            *lock(&WORKTREE_RUN) = Some((project.to_owned(), item.to_owned()));
            let mut progress = |line: &str| progress_line(line);
            let git = GitCli::new(path).with_stop(&INTERRUPTED);
            let lock = JournalFiles::new();
            let checkout = Checkout {
                agents: &agents,
                journal: &journal,
                settings: &settings,
            };
            let ports = WorktreePorts::new(&items, &git, &git, &lock, &SystemClock, &checkout);
            orq_core::run_in_worktree(project, item, BASE, &ports, &mut progress)
        } else {
            let mut progress = |line: &str| progress_line(line);
            run_item(
                project,
                item,
                BASE,
                &agents,
                &journal,
                &settings,
                &mut progress,
            )
        };
        finish(result.map(|_| ()).map_err(|refusal| refusal.to_string()));
    }
    match orq_core::dry_run(project, item, &shipcraft, &items) {
        Ok(plan) => {
            show(plan);
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            say(refusal);
            ExitCode::from(1)
        }
    }
}

/// `orq report <project> [<item>] [--json]` (item 019): reads the journal, then
/// `shipcraft report --json` once (item 041); starts no session and installs no signal
/// handler.
fn report(args: &[String]) -> ExitCode {
    let json = args.iter().any(|arg| arg == "--json");
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--json" {
            continue;
        } else if arg.starts_with('-') {
            return report_usage(json);
        } else {
            positional.push(arg.as_str());
        }
    }
    let (project, item) = match positional[..] {
        [project] => (project, None),
        [project, item] => (project, Some(item)),
        _ => return report_usage(json),
    };
    let git = GitCli::new(Path::new(project));
    let shipcraft = ShipcraftCli::new(Path::new(project));
    let numbers =
        match orq_core::report_numbers(project, item, &git, &JournalFiles::new(), &shipcraft) {
            Ok(numbers) => numbers,
            Err(refusal) => return refuse("report", json, &refusal),
        };
    {
        let mut stderr = std::io::stderr().lock();
        for notice in numbers.notices() {
            let _ = writeln!(stderr, "{notice}");
        }
    }
    let text = if json {
        serde_json::to_string_pretty(&report_json(&numbers)).unwrap_or_default()
    } else {
        numbers.to_string()
    };
    let mut stdout = std::io::stdout().lock();
    // A closed pipe (`orq report | head`) is not an error of the report.
    let _ = writeln!(stdout, "{text}");
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

fn report_usage(json: bool) -> ExitCode {
    usage_error("report", json, REPORT_USAGE)
}

fn sha_json(sha: Option<Sha>) -> Value {
    sha.map_or(Value::Null, |sha| json!(sha.as_str()))
}

fn tokens_json(tokens: &Tokens) -> Map<String, Value> {
    let mut object = Map::new();
    object.insert("input".into(), json!(tokens.input()));
    object.insert("cache_read".into(), json!(tokens.cache_read()));
    object.insert("cache_write".into(), json!(tokens.cache_write()));
    object.insert("output".into(), json!(tokens.output()));
    object.insert("reasoning".into(), json!(tokens.reasoning()));
    object
}

fn sums_json(sums: &Sums) -> Map<String, Value> {
    let results: Map<String, Value> = [
        AttemptResult::Ok,
        AttemptResult::WrongTest,
        AttemptResult::Refused,
        AttemptResult::Failed,
        AttemptResult::Interrupted,
    ]
    .into_iter()
    .map(|r| (r.name().to_owned(), json!(sums.count(r))))
    .collect();
    let tokens: Vec<Value> = sums
        .tokens()
        .iter()
        .map(|(agent, tokens)| {
            let mut object = tokens_json(tokens);
            object.insert("agent".into(), json!(agent));
            Value::Object(object)
        })
        .collect();
    let json = json!({
        "attempts": sums.attempts(),
        "open": sums.open(),
        "closed": sums.closed(),
        "results": results,
        "timed": sums.timed(),
        "wall_ms": sums.wall_ms(),
        "cost_known": sums.cost_known(),
        "cost_usd": sums.cost_usd(),
        "tokens": tokens,
    });
    match json {
        Value::Object(object) => object,
        _ => Map::new(),
    }
}

fn attempt_json(attempt: &AttemptNumbers) -> Value {
    let key = attempt.key();
    let start = attempt.start();
    let end = attempt.end();
    let role = start.map(AttemptStart::role);
    let mut locks: Vec<&str> = vec![];
    for lock in [
        start.and_then(AttemptStart::lock),
        end.and_then(AttemptEnd::lock),
    ]
    .into_iter()
    .flatten()
    {
        if !locks.contains(&lock) {
            locks.push(lock);
        }
    }
    let guides = start.and_then(AttemptStart::guides).map(|guides| {
        guides
            .iter()
            .map(|(path, version)| (path.clone(), json!(version)))
            .collect::<Map<String, Value>>()
    });
    let fix = start.and_then(AttemptStart::fix);
    json!({
        "phase": key.phase().name(),
        "attempt": key.attempt(),
        "agent": role.map(|r| r.agent.as_str()),
        "model": role.and_then(|r| r.model.as_deref()),
        "effort": role.and_then(|r| r.effort.as_deref()),
        "pack": start.map(AttemptStart::pack),
        "guides": guides,
        "reason": fix.map(|(reason, _)| reason.name()),
        "head": sha_json(fix.map(|(_, head)| head)),
        "locks": locks,
        "started": start.map(|s| s.at().to_string()),
        "ended": end.map(|e| e.at().to_string()),
        "result": end.map(|e| e.result().name()),
        "wall_ms": attempt.wall_ms(),
        "tokens": attempt.tokens().map(|t| Value::Object(tokens_json(&t))),
        "cost_usd": end.and_then(AttemptEnd::cost_usd),
        "fix_commit": sha_json(end.and_then(AttemptEnd::fix_commit)),
    })
}

fn item_json(item: &ItemNumbers) -> Value {
    let phases: Vec<Value> = item
        .phases()
        .iter()
        .map(|(phase, sums)| {
            let mut object = sums_json(sums);
            object.insert("phase".into(), json!(phase.name()));
            Value::Object(object)
        })
        .collect();
    let rounds: Vec<Value> = item
        .rounds()
        .iter()
        .map(|round| {
            json!({
                "reason": round.reason().name(),
                "head": round.head().as_str(),
                "attempts": round.attempts(),
                "last": round.last().map(AttemptResult::name),
                "fix_commit": sha_json(round.fix_commit()),
            })
        })
        .collect();
    json!({
        "item": item.item(),
        "human_minutes": Value::Null,
        "attempts": item.attempts().iter().map(attempt_json).collect::<Vec<_>>(),
        "phases": phases,
        "rounds": rounds,
        "ci_fix_rounds": item.ci_fix_rounds(),
        "review_fix_rounds": item.review_fix_rounds(),
        "locks": item.locks(),
        "total": Value::Object(sums_json(item.total())),
    })
}

/// One lock of `"shipcraft"`'s items (item 041); every key from `"change_kind"` on is null
/// without a row.
fn lock_join_json(lock: &orq_core::LockJoin) -> Value {
    let row = lock.row();
    json!({
        "lock": lock.lock(),
        "recorded": lock.recorded(),
        "not_measured": lock.not_measured(),
        "change_kind": row.map(|r| r.change_kind()),
        "fixes_release": row.and_then(|r| r.fixes_release()),
        "state": row.map(|r| r.state()),
        "redos": row.map(|r| r.redos()),
        "reviews": row.map(|r| {
            let (passed, refused, error) = r.reviews();
            json!({"passed": passed, "refused": refused, "error": error})
        }),
        "first_review_approved": row.and_then(|r| r.first_review_approved()),
        "red_to_merge": row.and_then(|r| r.red_to_merge()),
        "unobserved": row.map(|r| r.unobserved()),
    })
}

fn pr_delivery_json(pr: &orq_core::PrDelivery) -> Value {
    json!({
        "pr": pr.pr(),
        "locks": pr.locks(),
        "rounds": pr.rounds(),
        "changes_requested": pr.changes_requested(),
        "first_round_approved": pr.first_round_approved(),
        "red_to_merge": pr.red_to_merge(),
    })
}

/// The top-level `"shipcraft"` key (item 041).
fn delivery_json(delivery: Option<&orq_core::DeliveryNumbers>) -> Value {
    let Some(delivery) = delivery else {
        return Value::Null;
    };
    json!({
        "used": delivery.used(),
        "measured": delivery.measured(),
        "reason": delivery.reason(),
        "skipped_lines": delivery.skipped(),
        "items": delivery.items().iter().map(|item| json!({
            "item": item.item(),
            "not_measured": item.not_measured(),
            "locks": item.locks().iter().map(lock_join_json).collect::<Vec<_>>(),
            "prs": item.prs().iter().map(pr_delivery_json).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

/// `orq report --json`'s document, version 1 (item 019, "The JSON document"; item 041
/// adds `"shipcraft"`).
fn report_json(numbers: &Numbers) -> Value {
    let mut doc = json!({
        "schema": "orq-report",
        "version": 1,
        "journal": numbers.path(),
        "skipped_lines": numbers.skipped(),
        "items": numbers.items().iter().map(item_json).collect::<Vec<_>>(),
        "not_measured": NOT_MEASURED,
        "shipcraft": delivery_json(numbers.delivery()),
    });
    if let (Some(waits), Value::Object(map)) = (outside_waits_json(numbers), &mut doc) {
        map.insert("outside_waits".into(), waits);
    }
    doc
}

/// Item 054: the `outside_waits` key, `None` when no item has an entry.
fn outside_waits_json(numbers: &Numbers) -> Option<Value> {
    let all = numbers.outside_waits();
    let entries: Vec<&OutsideWaits> = all.iter().flatten().collect();
    if entries.is_empty() {
        return None;
    }
    let median = outside_median(&all);
    let items: Vec<Value> = entries
        .iter()
        .map(|entry| {
            let waits: Vec<Value> = entry
                .waits()
                .iter()
                .map(|wait| {
                    let (phase, attempt, result, lock) = match wait.start() {
                        OutsideWaitStart::Stop {
                            phase,
                            attempt,
                            result,
                        } => (
                            Some(phase.name()),
                            Some(*attempt),
                            Some(result.name()),
                            None,
                        ),
                        OutsideWaitStart::Merge { lock } => (None, None, None, Some(lock.as_str())),
                        _ => (None, None, None, None),
                    };
                    json!({
                        "kind": wait.start().kind(),
                        "phase": phase,
                        "attempt": attempt,
                        "result": result,
                        "lock": lock,
                        "from": wait.from().to_string(),
                        "until": wait.until().map(|t| t.to_string()),
                        "ended_by": wait.end().name(),
                        "ms": wait.ms(),
                    })
                })
                .collect();
            json!({
                "item": entry.item(),
                "waits": waits,
                "waited_ms": entry.waited_ms(),
                "open": entry.open(),
                "merge_waits_unknown": entry.merge_waits_unknown(),
                "outside_actions": {
                    "merges": entry.merges(),
                    "reruns": entry.reruns(),
                    "hand_repairs": entry.hand_repairs(),
                },
                "orq_actions": {
                    "sessions": entry.sessions(),
                    "repairs": entry.repairs(),
                },
            })
        })
        .collect();
    Some(json!({
        "median_ms": median.median_ms(),
        "median_items": median.items(),
        "left_out_open": median.open_items(),
        "left_out_merge_wait_unknown": median.unknown_items(),
        "effort_not_measured": OUTSIDE_EFFORT,
        "items": items,
    }))
}

fn main() -> ExitCode {
    let args = match argv::decode(std::env::args_os().skip(1)) {
        Ok(args) => args,
        Err(code) => return code,
    };
    match args.first().map(String::as_str) {
        Some("--version") if args.len() == 1 => {
            show(format_args!("orq {}", env!("ORQ_VERSION")));
            ExitCode::SUCCESS
        }
        Some("run") => run(&args[1..]),
        Some("report") => report(&args[1..]),
        Some("status") => status(&args[1..]),
        Some("queue") => queue(&args[1..]),
        Some("pending") => pending::pending(&args[1..]),
        Some("answer") => answer::answer(&args[1..]),
        _ => usage(),
    }
}

/// `orq status <file> [--json]` (item 028): reads the queue file and each project's facts
/// without writing, takes no lock a run waits for, never fetches and installs no signal handler.
fn status(args: &[String]) -> ExitCode {
    let json = args.iter().any(|arg| arg == "--json");
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--json" {
            continue;
        } else if arg.starts_with('-') {
            return status_usage(json);
        } else {
            positional.push(arg.as_str());
        }
    }
    let [file] = positional[..] else {
        return status_usage(json);
    };
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => return refuse("status", json, refused.refusal()),
    };
    let view = queue_view(&spec);
    let text = if json {
        serde_json::to_string_pretty(&status_json(&spec, &view)).unwrap_or_default()
    } else {
        view.to_string()
    };
    let mut stdout = std::io::stdout().lock();
    // A closed pipe (`orq status | head`) is not an error of the view.
    let _ = writeln!(stdout, "{text}");
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

fn status_usage(json: bool) -> ExitCode {
    usage_error("status", json, STATUS_USAGE)
}

/// The view `orq status` and `orq pending` read: the queue file's projects gathered with the
/// held item locks of its folder, as the loop gathers them (item 064). When the locks cannot
/// be listed, the view fails closed, as the loop does.
pub(crate) fn queue_view(spec: &QueueSpec) -> StatusView {
    match ItemLockFiles::new(&spec.folder()).held_items() {
        Ok(held) => {
            let extra: Vec<(&str, &str)> = held
                .iter()
                .map(|(project, item)| (project.as_str(), item.as_str()))
                .collect();
            let (projects, sessions, runners) = gather_queue(spec, &extra);
            status_view(spec, &projects, &sessions, &runners)
        }
        Err(e) => {
            let (projects, sessions, runners) = gather_queue(spec, &[]);
            status_view_locks_unlisted(spec, &projects, &sessions, &runners, &e)
        }
    }
}

/// Gathers every project of the queue file and probes its slots, all without writing
/// (item 028). `extra` adds `(project, item)` ids to gather beyond the entries (item 030).
fn gather_queue(
    spec: &QueueSpec,
    extra: &[(&str, &str)],
) -> (Vec<ProjectView>, Vec<SlotState>, Vec<SlotState>) {
    let projects = gather_projects(spec, extra);
    let slots = SlotFiles::new(&spec.folder(), Arc::new(AgentCli::new()));
    let limits = spec.limits();
    let sessions = (1..=limits.sessions())
        .map(|k| slots.probe_slot(SlotKind::Session, k))
        .collect();
    let runners = (1..=limits.runners())
        .map(|k| slots.probe_slot(SlotKind::Runner, k))
        .collect();
    (projects, sessions, runners)
}

/// The queue's fetch of one project's base: `GitCli::fetch_base` in its checkout (item 031).
struct GitBaseFetch;
impl orq_core::BaseFetch for GitBaseFetch {
    fn fetch(
        &self,
        project: &orq_core::QueueProject,
        base: &str,
    ) -> Result<orq_core::BaseState, orq_core::ToolError> {
        match project.path() {
            Some(path) => orq_core::RemoteBase::fetch_base(&GitCli::new(path), base),
            None => Err(orq_core::ToolError::Failed {
                what: "git fetch".into(),
                detail: format!(
                    "the queue file gives no path for project {}",
                    project.name()
                ),
            }),
        }
    }
}

/// `gather_queue`'s project part: every project of the queue file, read without writing and
/// with no slot probe (items 028 and 030), then each project of `extra` the file does not
/// name, as a project that cannot be read (items 030 and 064).
fn gather_projects(spec: &QueueSpec, extra: &[(&str, &str)]) -> Vec<ProjectView> {
    let folder = spec.folder();
    let item_locks = ItemLockFiles::new(&folder);
    let journal = JournalFiles::new();
    // Item 069: the queue file's answers; one that cannot be read gives no answer, and one
    // dated after this clock (stepped back, or written by hand) is dropped.
    let now = SystemClock.now();
    let answers: Vec<PendingAnswer> = AnswerFiles::new(&folder)
        .answers()
        .unwrap_or_default()
        .into_iter()
        .filter(|answer| answer.at() <= now)
        .collect();
    let mut views: Vec<ProjectView> = spec
        .projects()
        .iter()
        .map(|project| {
            let name = project.name();
            let ids: Vec<&str> = spec
                .entries()
                .iter()
                .filter(|entry| entry.project() == name)
                .map(QueueEntry::item)
                .chain(
                    extra
                        .iter()
                        .filter(|(p, _)| *p == name)
                        .map(|(_, item)| *item),
                )
                .collect();
            let path = project.path().unwrap_or(Path::new(""));
            let git = GitCli::new(path);
            let items = ItemFiles::new(path);
            gather_project(
                project,
                &ids,
                &StatusPorts::new(&git, &journal, &journal, &item_locks, &items)
                    .with_base_read(&git)
                    .with_answers(&answers),
            )
        })
        .collect();
    // A held item lock of a project the file no longer names (for example removed while
    // its run goes on) still counts toward overall work in progress, but its facts cannot
    // be gathered: fail closed, as for a project that cannot be read.
    let mut unlisted: Vec<(&str, Vec<&str>)> = Vec::new();
    for (project, item) in extra {
        if spec.projects().iter().any(|p| p.name() == *project) {
            continue;
        }
        match unlisted.iter_mut().find(|(p, _)| p == project) {
            Some((_, items)) => items.push(item),
            None => unlisted.push((project, vec![item])),
        }
    }
    for (project, items) in unlisted {
        views.push(gather_unlisted(project, &items, &item_locks));
    }
    views
}

/// The queue's facts: item 028's gathering, without slot probes, through `queue_facts_of`
/// (item 030). Item 070: with `pending`, also the waits `orq pending` lists, read from the
/// same views with no file.
struct GatheredFacts {
    pending: bool,
}
impl QueueFacts for GatheredFacts {
    fn gather(&self, spec: &QueueSpec, extra: &[(String, String)]) -> QueueFactsRead {
        let extra: Vec<(&str, &str)> = extra
            .iter()
            .map(|(project, item)| (project.as_str(), item.as_str()))
            .collect();
        let views = gather_projects(spec, &extra);
        let read = queue_facts_of(&views);
        if self.pending {
            read.with_pending(pending_waits(spec, &status_view(spec, &views, &[], &[])))
        } else {
            read
        }
    }
}

/// `orq queue`'s first stop signal (item 032): set by the handler, 0 before one.
static QUEUE_FIRST: AtomicUsize = AtomicUsize::new(0);
/// Armed by the first stop signal: a second one exits at once with 128 + its number.
static QUEUE_ARMED: AtomicBool = AtomicBool::new(false);

/// The `QueueStop` port over [`QUEUE_FIRST`] (item 032).
struct SignalStop;
impl QueueStop for SignalStop {
    fn stopped(&self) -> Option<i32> {
        match QUEUE_FIRST.load(Ordering::SeqCst) {
            0 => None,
            n => i32::try_from(n).ok(),
        }
    }
}

/// True when SIGHUP was inherited as ignored, as under `nohup` (item 032 choice 8): a shell
/// that sends itself SIGHUP then lives and exits 0 (through the support layer, item 091).
#[cfg(unix)]
fn hangup_ignored() -> bool {
    orq_platform::hangup_ignored()
}

/// Item 032: the flags over `WATCHED` (SIGHUP left out when it was ignored). The first
/// signal stores its number and arms; a second exits at once with 128 + its number.
/// Item 070: with a notifier, a watcher thread, set up before the flags, stops it at the
/// first signal, so a running notify program's group is killed and no later one starts.
#[cfg(unix)]
fn watch_queue_signals(notifier: Option<CommandNotifier>) -> std::io::Result<()> {
    let ignored = hangup_ignored();
    let watched: Vec<i32> = WATCHED
        .into_iter()
        .filter(|signal| !(*signal == SIGHUP && ignored))
        .collect();
    if let Some(notifier) = notifier {
        let mut signals = Signals::new(&watched)?;
        std::thread::spawn(move || {
            if signals.forever().next().is_some() {
                notifier.stop();
            }
        });
    }
    for signal in WATCHED {
        if signal == SIGHUP && ignored {
            continue;
        }
        let number = usize::try_from(signal).map_err(std::io::Error::other)?;
        signal_hook::flag::register_conditional_shutdown(signal, 128 + signal, &QUEUE_ARMED)?;
        signal_hook::flag::register_usize(signal, &QUEUE_FIRST, number)?;
        signal_hook::flag::register(signal, &QUEUE_ARMED)?;
    }
    Ok(())
}

/// `orq queue <file> [--once]` (item 030): holds the queue lock, plans from the facts
/// `orq status` gathers and starts each item it can as an `orq run --worktree --queue`
/// child. On SIGINT, SIGTERM or SIGHUP (item 032) it starts nothing more, prints a line per
/// child that keeps running and exits 128 + n; its children, in their own process groups,
/// get no signal.
fn queue(args: &[String]) -> ExitCode {
    let mut once = false;
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--once" {
            once = true;
        } else if arg.starts_with('-') {
            return queue_usage();
        } else {
            positional.push(arg.as_str());
        }
    }
    let [file] = positional[..] else {
        return queue_usage();
    };
    if std::env::var_os(SESSION_MARKER).is_some() {
        say(queue_session_refusal(SESSION_MARKER));
        return ExitCode::from(1);
    }
    let source = QueueFile::new();
    let spec = match source.read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => {
            say(refused.refusal());
            return ExitCode::from(1);
        }
    };
    // Item 070: the queue's own notifier, from the file's one `--notify`, before the lock.
    let notify = spec
        .flags()
        .iter()
        .find_map(|flag| flag.strip_prefix("--notify="));
    let notifier = match notify
        .map(|path| notify_program("orq queue", path))
        .transpose()
    {
        Ok(notifier) => notifier,
        Err(refusal) => {
            say(refusal);
            return ExitCode::from(1);
        }
    };
    let program = match std::env::current_exe().and_then(std::fs::canonicalize) {
        Ok(program) => program,
        Err(e) => {
            say(Refusal::new(
                "orq",
                "orq queue cannot find its own program",
                &e.to_string(),
                "run orq queue through the full path of the orq program, then report the detail if it fails again",
            ));
            return ExitCode::from(1);
        }
    };
    let folder = spec.folder();
    let held = ItemLockFiles::new(&folder);
    let lock = QueueLockFile::new(&folder);
    let children = ChildProcesses::new(&program);
    let facts = GatheredFacts {
        pending: notifier.is_some(),
    };
    let mut ports = QueuePorts::new(
        &source,
        &facts,
        &held,
        &lock,
        &children,
        &SystemClock,
        &SystemClock,
    )
    .with_base_fetch(&GitBaseFetch)
    .with_stop(&SignalStop)
    .with_wait_lines();
    if let Some(notifier) = &notifier {
        ports = ports.with_notifier(notifier);
    }
    if let Err(e) = watch_queue_signals(notifier.clone()) {
        say(Refusal::new(
            "orq",
            "orq queue cannot install its signal handlers",
            &e.to_string(),
            "report the detail; orq queue does not start without them",
        ));
        return ExitCode::from(1);
    }
    let mut out = |line: &str| {
        let mut stdout = std::io::stdout().lock();
        // A closed stdout is not an error of the queue.
        let _ = writeln!(stdout, "{line}");
        let _ = stdout.flush();
    };
    match queue_loop(&spec, once, &ports, &mut out) {
        Ok(end) => ExitCode::from(end.exit_code()),
        Err(refusal) => {
            say(refusal);
            ExitCode::from(1)
        }
    }
}

fn queue_usage() -> ExitCode {
    say(QUEUE_USAGE);
    ExitCode::from(2)
}

/// `*` when whole, else the names joined by `,` (the view's text).
fn areas_json(areas: &Areas) -> String {
    if areas.is_whole() {
        "*".into()
    } else {
        areas.names().join(",")
    }
}

fn row_json(row: &JournalRow) -> Value {
    match row {
        JournalRow::Start(start) => json!({
            "kind": "start",
            "phase": start.key().phase().name(),
            "attempt": start.key().attempt(),
            "at": start.at().to_string(),
            "result": Value::Null,
        }),
        JournalRow::End(end) => json!({
            "kind": "end",
            "phase": end.key().phase().name(),
            "attempt": end.key().attempt(),
            "at": end.at().to_string(),
            "result": end.result().name(),
        }),
        _ => Value::Null,
    }
}

fn item_status_json(folder: &Path, project: &str, item: &ItemStatus) -> Value {
    let item_lock = item.item_lock().map(|state| {
        let path = folder
            .join("items")
            .join(format!("{project}-{}.lock", item.id()));
        let holder = state.holder();
        json!({
            "path": path.display().to_string(),
            "held": state.held(),
            "pid": holder.map(ItemHolder::pid),
            "since": holder.map(|h| h.since().to_string()),
            "areas": holder.map(|h| areas_json(h.areas())),
        })
    });
    let run_lock = item.run_lock().map(|h| {
        json!({
            "path": h.path(),
            "pid": h.pid(),
            "item": h.item(),
            "since": h.since().map(|since| since.to_string()),
        })
    });
    json!({
        "id": item.id(),
        "areas": areas_json(item.areas()),
        "held_areas": item.held_areas().map(areas_json),
        "item_file_error": item.item_file_error(),
        "worktree": item.worktree().map(|p| p.display().to_string()),
        "old_layout": item.old_layout(),
        "branches": item.branches(),
        "item_lock": item_lock,
        "item_lock_error": item.item_lock_error(),
        "run_lock": run_lock,
        "run_lock_error": item.run_lock_error(),
        "last_row": item.rows().last().map_or(Value::Null, row_json),
        "card": {
            "complete": item.card().complete(),
            "criteria": item.card().criteria(),
            "gaps": item.card().gaps().iter().map(|gap| gap.name()).collect::<Vec<_>>(),
            "text": item.card().text(),
        },
    })
}

fn slot_json(index: usize, slot: &SlotState) -> Value {
    json!({
        "index": index + 1,
        "state": slot.name(),
        "pid": slot.pid(),
        "alive": slot.alive(),
        "session_dir": slot.session_dir(),
        "detail": slot.detail(),
        "path": slot.path().map(|p| p.display().to_string()),
    })
}

/// `orq status --json`'s document, version 1 (item 028, "The JSON document").
fn status_json(spec: &QueueSpec, view: &StatusView) -> Value {
    let folder = spec.folder();
    let limits = view.limits();
    let projects: Vec<Value> = view
        .projects()
        .iter()
        .map(|project| {
            let name = project.name();
            let in_progress: Vec<&str> = view
                .in_progress()
                .iter()
                .filter(|(p, _)| p == name)
                .map(|(_, id)| id.as_str())
                .collect();
            json!({
                "name": name,
                "path": project.path().display().to_string(),
                "problem": project.problem(),
                "card_gate": project.card_gate(),
                "stale_base": match (project.base_state(), project.base_error()) {
                    (Some(state), _) => state.name(),
                    (None, Some(_)) => "unknown",
                    (None, None) => "not_checked",
                },
                "stale_base_behind": match project.base_state() {
                    Some(orq_core::BaseState::Current) => Some(0),
                    Some(orq_core::BaseState::Behind(n)) => Some(n),
                    _ => None,
                },
                "stale_base_detail": match (project.base_state(), project.base_error()) {
                    (Some(state), _) => state.detail().map(str::to_owned),
                    (None, error) => error.map(str::to_owned),
                },
                "wip": {"used": view.project_wip_used(name), "allowed": project.wip()},
                "in_progress": in_progress,
                "items": project
                    .items()
                    .iter()
                    .map(|item| item_status_json(&folder, name, item))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    let slots = |kind: SlotKind| -> Vec<Value> {
        view.slots(kind)
            .iter()
            .enumerate()
            .map(|(index, slot)| slot_json(index, slot))
            .collect()
    };
    let entries: Vec<Value> = view
        .entries()
        .iter()
        .map(|entry| {
            json!({
                "list": entry.list(),
                "project": entry.entry().project(),
                "item": entry.entry().item(),
                "state": entry.word(),
                "start": entry.start(),
                "reason": entry.reason(),
                "phase": entry.phase().map(Phase::name),
                "holder": entry.holder(),
                "area": entry.area(),
                "text": entry.text(),
                "answer": entry.answer().map(PendingChoice::name),
            })
        })
        .collect();
    json!({
        "schema": STATUS_SCHEMA,
        "version": STATUS_VERSION,
        "file": view.file().display().to_string(),
        "limits": {
            "wip": {"used": view.wip_used(), "allowed": limits.wip()},
            "sessions": {"used": view.slots_used(SlotKind::Session), "allowed": limits.sessions()},
            "runners": {"used": view.slots_used(SlotKind::Runner), "allowed": limits.runners()},
        },
        "projects": projects,
        "slots": {"sessions": slots(SlotKind::Session), "runners": slots(SlotKind::Runner)},
        "entries": entries,
        "item_locks_error": view.item_locks_error(),
    })
}

/// Writes `text` and a newline to stderr. A failed write, such as a closed pipe, is ignored:
/// the command keeps its own exit code (item 063; spec-06 point 1).
fn say(text: impl std::fmt::Display) {
    use std::io::Write as _;
    let _ = writeln!(std::io::stderr(), "{text}");
}

/// Item 082: `refusal` of `command`, exit 1. Under `--json`, its `orq-error` document on
/// stdout; else its lines on stderr, as before.
pub(crate) fn refuse(command: &str, json: bool, refusal: &Refusal) -> ExitCode {
    if json {
        let args: Map<String, Value> = refusal
            .args()
            .iter()
            .map(|(key, value)| ((*key).to_owned(), json!(value)))
            .collect();
        show_json(&error_json(
            command,
            refusal.code(),
            refusal.by(),
            refusal.what(),
            (refusal.why(), refusal.next()),
            refusal.text(),
            args,
        ));
    } else {
        say(refusal);
    }
    ExitCode::from(1)
}

/// Item 082: the usage `line` of `command`, exit 2. Under `--json`, the `orq-error`
/// document with code `usage` on stdout; else the line on stderr, as before.
pub(crate) fn usage_error(command: &str, json: bool, line: &str) -> ExitCode {
    if json {
        let what = line.strip_prefix("orq: usage: ").unwrap_or(line);
        show_json(&error_json(
            command,
            orq_core::refusal_code::USAGE,
            "orq",
            what,
            ("", ""),
            line,
            Map::new(),
        ));
    } else {
        say(line);
    }
    ExitCode::from(2)
}

/// Item 082: the `orq-error` document, version 1.
fn error_json(
    command: &str,
    code: &str,
    by: &str,
    what: &str,
    (why, next): (&str, &str),
    text: &str,
    args: Map<String, Value>,
) -> Value {
    json!({
        "schema": orq_core::ERROR_SCHEMA,
        "version": orq_core::ERROR_VERSION,
        "command": command,
        "code": code,
        "by": by,
        "what": what,
        "why": why,
        "next": next,
        "text": text,
        "lines": text.split('\n').collect::<Vec<_>>(),
        "args": args,
    })
}

/// Item 082: `value` as pretty JSON on stdout, as `show` writes.
fn show_json(value: &Value) {
    show(serde_json::to_string_pretty(value).unwrap_or_default());
}

/// Writes `text` and a newline to stdout under its lock and flushes it. A failed write is
/// ignored, as item 019 does for `orq report` (item 063).
fn show(text: impl std::fmt::Display) {
    use std::io::Write as _;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
}

/// Not Unix: the signal watch of `orq run` refuses until ADR-011 stage 2 (item 091), so
/// `orq run` refuses before it starts anything.
#[cfg(not(unix))]
fn watch_signals(
    _agents: Arc<AgentCli>,
    _draft: Option<Arc<DraftCli>>,
    _journal: Arc<JournalFiles>,
    _notifier: Option<CommandNotifier>,
) -> std::io::Result<()> {
    Err(orq_platform::unsupported())
}

/// Not Unix: the signal watch of `orq queue` refuses until ADR-011 stage 2 (item 091), so
/// `orq queue` refuses before it starts anything.
#[cfg(not(unix))]
fn watch_queue_signals(_notifier: Option<CommandNotifier>) -> std::io::Result<()> {
    Err(orq_platform::unsupported())
}
