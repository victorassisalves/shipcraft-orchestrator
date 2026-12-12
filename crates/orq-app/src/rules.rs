//! Safety checks shared by entry points (item 093).
use orq_adapter_notify::CommandNotifier;
use orq_core::{ItemLockGuard, QueueSpec, Refusal};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Environment {
    /// The process runs inside an agent session orq started.
    pub agent_session: bool,
}
impl Environment {
    pub fn read() -> Environment {
        Environment {
            agent_session: std::env::var_os(orq_adapter_agent::SESSION_MARKER).is_some(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionCommand {
    Run,
    Queue,
    Answer,
}

pub fn session_refusal(_command: SessionCommand, _env: &Environment) -> Option<Refusal> {
    None
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RunRequest<'a> {
    pub project: &'a str,
    pub item: &'a str,
    pub worktree: bool,
    pub draft: bool,
    /// `--queue=<file>`.
    pub queue: Option<&'a str>,
    /// `--notify=<absolute path>`.
    pub notify: Option<&'a str>,
}

pub struct RunChecked {
    pub queue: Option<QueueSpec>,
    pub notifier: Option<CommandNotifier>,
    pub item_lock: Option<ItemLockGuard>,
}

pub fn run_checks(_request: &RunRequest<'_>, _env: &Environment) -> Result<RunChecked, Refusal> {
    Ok(RunChecked {
        queue: None,
        notifier: None,
        item_lock: None,
    })
}

pub fn notify_program(_command: &str, path: &str) -> Result<CommandNotifier, Refusal> {
    CommandNotifier::new(std::path::Path::new(path)).map_err(|_| Refusal::new("orq", "", "", ""))
}
