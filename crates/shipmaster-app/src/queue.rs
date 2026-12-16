//! `orq queue`'s use case (ADR-012, item 097), in two steps so an entry point can install
//! its signal handlers in between: [`prepare`] makes the checks before the lock, and
//! [`PreparedQueue::run`] builds the ports and runs the queue loop (item 030). It never
//! reads argv, prints or exits.
use crate::read::{GitBaseFetch, gather_projects};
use crate::rules::{Environment, SessionCommand, notify_program, session_refusal};
use shipmaster_adapter_agent::ChildProcesses;
use shipmaster_adapter_item_files::QueueFile;
use shipmaster_adapter_journal::{ItemLockFiles, QueueLockFile, SystemClock};
use shipmaster_adapter_notify::CommandNotifier;
use shipmaster_core::{
    QueueEnd, QueueFacts, QueueFactsRead, QueuePorts, QueueSource, QueueSpec, QueueStop, Refusal,
    pending_waits, queue_facts_of, queue_loop, status_view,
};
use std::path::Path;
use std::time::SystemTime;

/// What `orq queue` read and checked before its lock: the queue file's source, its spec
/// and its notifier.
pub struct PreparedQueue {
    source: QueueFile,
    spec: QueueSpec,
    notifier: Option<CommandNotifier>,
}

/// Stops the queue's notify program (item 070); only a queue file with `--notify` gives one.
#[derive(Clone)]
pub struct QueueHandle {
    notifier: CommandNotifier,
}

impl QueueHandle {
    /// Stops the notify program: a running one's group is killed and no later one starts.
    pub fn stop(&self) {
        self.notifier.stop();
    }
}

/// `orq queue <file>`'s checks before its lock, in today's order: the `ORQ_SESSION` refusal,
/// the queue file's refusal, then its `--notify` refusal.
pub fn prepare(file: &Path, env: &Environment) -> Result<PreparedQueue, Refusal> {
    if let Some(refusal) = session_refusal(SessionCommand::Queue, env) {
        return Err(refusal);
    }
    let source = QueueFile::new();
    let spec = source
        .read(file)
        .map_err(|refused| refused.refusal().clone())?;
    // Item 070: the queue's own notifier, from the file's one `--notify`, before the lock.
    let notifier = spec
        .flags()
        .iter()
        .find_map(|flag| flag.strip_prefix("--notify="))
        .map(|path| notify_program("shipmaster queue", path).map(|program| program.0))
        .transpose()?;
    Ok(PreparedQueue {
        source,
        spec,
        notifier,
    })
}

impl PreparedQueue {
    /// The handle the signal watcher stops the notify program with; `None` without one.
    pub fn handle(&self) -> Option<QueueHandle> {
        self.notifier
            .clone()
            .map(|notifier| QueueHandle { notifier })
    }

    /// The queue loop (item 030): holds the queue lock, starts each item it can as a child
    /// `program run … --worktree --queue=<file>`, writes each line to `out`; `stop` is the
    /// entry point's signal flag (item 032).
    pub fn run(
        self,
        program: &Path,
        once: bool,
        stop: &dyn QueueStop,
        out: &mut dyn FnMut(&str),
    ) -> Result<QueueEnd, Refusal> {
        let folder = self.spec.folder();
        let held = ItemLockFiles::new(&folder);
        let lock = QueueLockFile::new(&folder);
        let children = ChildProcesses::new(program);
        let facts = GatheredFacts {
            pending: self.notifier.is_some(),
        };
        let mut ports = QueuePorts::new(
            &self.source,
            &facts,
            &held,
            &lock,
            &children,
            &SystemClock,
            &SystemClock,
        )
        .with_base_fetch(&GitBaseFetch)
        .with_stop(stop)
        .with_wait_lines();
        if let Some(notifier) = &self.notifier {
            ports = ports.with_notifier(notifier);
        }
        queue_loop(&self.spec, once, &ports, out)
    }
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
        let view = status_view(spec, &views, &[], &[]);
        // Item 122: remove the events of each item this pass sees done, and old session files.
        let done: Vec<String> = view
            .entries()
            .iter()
            .filter(|entry| entry.word() == "done")
            .map(|entry| format!("{}-{}", entry.entry().project(), entry.entry().item()))
            .collect();
        shipmaster_adapter_agent::events::clean(&spec.folder(), &done, SystemTime::now());
        let read = queue_facts_of(&views);
        if self.pending {
            read.with_pending(pending_waits(spec, &view))
        } else {
            read
        }
    }
}

impl PreparedQueue {
    /// Record the checked queue in the home list before taking its lock (item 142); the
    /// stderr line when it cannot be added. It never stops the queue.
    pub fn record(&self, home: Option<&Path>) -> Option<String> {
        crate::find::record(&self.spec, home)
    }
}

/// Item 143: the result of starting a background queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Started {
    Started {
        file: std::path::PathBuf,
        pid: u32,
        log: std::path::PathBuf,
    },
    AlreadyRuns {
        file: std::path::PathBuf,
        pid: Option<u32>,
        since: Option<shipmaster_core::Timestamp>,
    },
}

/// RED stub for item 143.
pub fn start(_file: &Path, _program: &Path, _env: &Environment) -> Result<Started, Refusal> {
    Err(Refusal::new(
        "shipmaster",
        "not implemented",
        "not implemented",
        "not implemented",
    ))
}

/// RED stub for item 143.
pub fn started_text(_started: &Started) -> String {
    String::new()
}
