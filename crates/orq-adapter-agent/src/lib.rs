use orq_core::{AgentRunner, SessionEnd, SessionRequest, ToolError};
use std::path::Path;

/// Starts codex and claude headless. `PermissionMode::Auto` is `-s workspace-write` for codex
/// and `--permission-mode auto` for claude. Tokens as each agent reports them: codex's input
/// includes its cached input; claude's input excludes cache reads and writes.
pub struct AgentCli {
    _stub: (),
}
impl AgentCli {
    /// `codex` and `claude` from the PATH of the child's environment (`Missing { program: "codex" }`
    /// or `"claude"`); the child gets orq's environment minus every `SHIPCRAFT_*` variable.
    pub fn new() -> AgentCli {
        Self { _stub: () }
    }
    /// Runs these programs; a missing one is `Missing { program: <that path> }`.
    pub fn with_programs(codex: &Path, claude: &Path) -> AgentCli {
        let _ = (codex, claude);
        Self::new()
    }
    /// The child's base environment is exactly these variables, minus every `SHIPCRAFT_*` one.
    pub fn with_environment(self, vars: &[(&str, &str)]) -> AgentCli {
        let _ = vars;
        self
    }
}
impl Default for AgentCli {
    fn default() -> Self {
        Self::new()
    }
}
impl AgentRunner for AgentCli {
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError> {
        let _ = request;
        Err(ToolError::Failed {
            what: "agent runner stub".into(),
            detail: "RED stub starts no process".into(),
        })
    }
}
