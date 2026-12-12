//! `orq`: the command line entry point (ADR-004). `main` decodes argv and dispatches
//! `--version`, `run`, `report`, `status`, `queue`, `pending` (in `pending.rs`) and
//! `answer` (in `answer.rs`); anything else prints the usage line and exits 2.
//!
//! It is not yet the thin adapter ADR-004 asks for. Besides reading argv and printing,
//! it wires the adapters to the core's ports for `run` and `queue`, implements some ports
//! itself (`Checkout`, `GatheredFacts`, `SignalStop`), and watches SIGINT, SIGTERM and
//! SIGHUP, keeping a run's state for the interrupt refusals by folding its typed events
//! into `orq_core::RunState` (item 079). `orq-app` builds the documents (items 080 and
//! 094), checks the safety rules (item 093) and holds the read use cases (item 094).
//! ADR-012 moves the `run` and `queue` use cases and their wiring to `orq-app` in item 095.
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
use orq_adapter_journal::{ItemLockFiles, JournalFiles, QueueLockFile, SlotFiles, SystemClock};
use orq_adapter_notify::CommandNotifier;
use orq_adapter_shipcraft::ShipcraftCli;
use orq_app::rules::{
    Environment, RunRequest, SessionCommand, notify_program, run_checks, session_refusal,
};
use orq_core::{
    AgentRunner, Caps, CheckoutRun, DraftRunner, FixPorts, GreenPorts, ItemCheckout, ItemRun,
    ItemSource, JournalPorts, PrPorts, QueueSource, QueueSpec, Refusal, ResumePorts, RunPorts,
    ShipcraftPr, SlotPorts, SlottedAgents, SlottedDraft, SlottedPr, WallClock, WorktreePorts,
    interrupted_fix_refusal, interrupted_pr_refusal, interrupted_refusal,
    interrupted_repair_refusal,
};
use orq_core::{QueueFacts, QueueFactsRead, QueuePorts, QueueStop, queue_facts_of, queue_loop};
use orq_core::{RunEvent, RunState};
use orq_core::{pending_waits, status_view};
use serde_json::Value;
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
use std::time::Duration;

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

/// The signals that interrupt `orq run` (item 008 choice 1).
#[cfg(unix)]
const WATCHED: [i32; 3] = [SIGINT, SIGTERM, SIGHUP];
/// Set by the signal handler itself, at once: the main thread writes no result once it is set.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
/// Whoever takes it first, the watcher or the main thread, writes and exits (choice 7).
static EXIT: Mutex<()> = Mutex::new(());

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
    state: Arc<Mutex<RunState>>,
    worktree_run: Option<(String, String)>,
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
            let state = lock(&state).clone();
            let branch = state.branch();
            if let (Some(repair), Some(branch)) = (state.repair(), branch) {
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
            match (state.pr_stage(), branch, state.fix_round()) {
                (Some(Some(pr)), Some(branch), Some(head)) => {
                    interrupted_fix_refusal(signal_name(signal), branch, pr, &head, session)
                }
                (Some(pr), Some(branch), _) => {
                    interrupted_pr_refusal(signal_name(signal), branch, pr)
                }
                _ => interrupted_refusal(signal_name(signal), session, branch, BASE),
            }
            .to_string()
        }));
        let _exit = lock(&EXIT);
        if let Some(line) = worktree_kept(&state, worktree_run.as_ref()) {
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
fn worktree_kept(
    state: &Mutex<RunState>,
    worktree_run: Option<&(String, String)>,
) -> Option<String> {
    let (project, item) = worktree_run?;
    let state = lock(state).clone();
    let (w, b) = state.worktree()?;
    let (project, item) = (clean(project), clean(item));
    Some(format!(
        "orq: worktree {w} kept for {b}; run the Next line's commands in {w}, not in {project} (there, git stash and git reset act on your own work), then go on with orq run {project} {item} --worktree"
    ))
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
/// `orq run`'s progress event: its line written to stdout under its lock, then the event
/// folded into the run state (item 079).
/// Item 055: once the signal came, the line is not written; stdout's lock is released, the
/// event is still folded (it reports a step already done), and the thread parks for good,
/// so the watcher's lines are the last ones and it ends the process.
fn progress_line(state: &Mutex<RunState>, event: &RunEvent) {
    let mut stdout = std::io::stdout().lock();
    if INTERRUPTED.load(Ordering::SeqCst) {
        drop(stdout);
        lock(state).apply(event);
        wait_forever();
    }
    let _ = writeln!(stdout, "{event}");
    let _ = stdout.flush();
    drop(stdout);
    lock(state).apply(event);
}

fn run_item(
    dir: &str,
    item: &str,
    base: &str,
    agents: &AgentCli,
    journal: &JournalFiles,
    settings: &Settings<'_>,
    progress: &mut dyn FnMut(&RunEvent),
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
    orq_core::run_with_fixes_events(dir, item, base, SESSION_TIMEOUT, POLL, &ports, progress)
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
        self.run_events(run, &mut |event| progress(&event.to_string()))
    }
    fn run_events(
        &self,
        run: &CheckoutRun,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<ItemRun, Refusal> {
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
        // Items 073, 049, 050, 026, 020, 052 and 027: the safety checks of a write run, in
        // their order, before anything else of the run (`orq_app::rules`, item 093).
        let request = RunRequest {
            project,
            item,
            worktree,
            draft,
            queue,
            notify,
        };
        let checked = match run_checks(&request, &Environment::read()) {
            Ok(checked) => checked,
            Err(refusal) => {
                say(refusal);
                return ExitCode::from(1);
            }
        };
        // Item 027: the item lock's guard is never dropped: its open file keeps the lock until
        // the process exits, however it exits, and the text stays.
        if let Some(guard) = checked.item_lock {
            std::mem::forget(guard);
        }
        let (spec, notifier) = (checked.queue, checked.notifier);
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
        let state = Arc::new(Mutex::new(RunState::default()));
        let worktree_run = worktree.then(|| (project.to_owned(), item.to_owned()));
        let watched = watch_signals(
            Arc::clone(&agents),
            draft_runner.clone(),
            Arc::clone(&journal),
            notifier.clone(),
            Arc::clone(&state),
            worktree_run,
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
            let mut progress = |event: &RunEvent| progress_line(&state, event);
            let git = GitCli::new(path).with_stop(&INTERRUPTED);
            let lock = JournalFiles::new();
            let checkout = Checkout {
                agents: &agents,
                journal: &journal,
                settings: &settings,
            };
            let ports = WorktreePorts::new(&items, &git, &git, &lock, &SystemClock, &checkout);
            orq_core::run_in_worktree_events(project, item, BASE, &ports, &mut progress)
        } else {
            let mut progress = |event: &RunEvent| progress_line(&state, event);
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
    let numbers = match orq_app::read::report(project, item) {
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
        serde_json::to_string_pretty(&orq_app::json::report_document(&numbers)).unwrap_or_default()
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
    let orq_app::read::QueueRead { spec, view } = match orq_app::read::status(Path::new(file)) {
        Ok(read) => read,
        Err(refusal) => return refuse("status", json, &refusal),
    };
    let text = if json {
        serde_json::to_string_pretty(&orq_app::json::status_document(&spec, &view))
            .unwrap_or_default()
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
        let views = orq_app::read::gather_projects(spec, &extra);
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
    if let Some(refusal) = session_refusal(SessionCommand::Queue, &Environment::read()) {
        say(refusal);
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
    .with_base_fetch(&orq_app::read::GitBaseFetch)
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
        show_json(&orq_app::json::refusal_document(command, refusal));
    } else {
        say(refusal);
    }
    ExitCode::from(1)
}

/// Item 082: the usage `line` of `command`, exit 2. Under `--json`, the `orq-error`
/// document with code `usage` on stdout; else the line on stderr, as before.
pub(crate) fn usage_error(command: &str, json: bool, line: &str) -> ExitCode {
    if json {
        show_json(&orq_app::json::usage_document(command, line));
    } else {
        say(line);
    }
    ExitCode::from(2)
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
    _state: Arc<Mutex<RunState>>,
    _worktree_run: Option<(String, String)>,
) -> std::io::Result<()> {
    Err(orq_platform::unsupported())
}

/// Not Unix: the signal watch of `orq queue` refuses until ADR-011 stage 2 (item 091), so
/// `orq queue` refuses before it starts anything.
#[cfg(not(unix))]
fn watch_queue_signals(_notifier: Option<CommandNotifier>) -> std::io::Result<()> {
    Err(orq_platform::unsupported())
}
