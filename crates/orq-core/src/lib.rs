//! Core of the orchestrator: the item state machine, the scheduler and the ports.
//!
//! This crate knows nothing about git hosting, agents or user interfaces
//! (ADR-004). Adapters implement its ports; entry points translate to its
//! commands. `architecture/blueprint.toml` lists what it may depend on.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Behavior,
    Mechanical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Queued,
    Spec,
    Red,
    Green,
    Pr,
    Ci,
    Review,
    Merge,
    Done,
    Fix,
    Waiting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fact {
    Started,
    SpecReady,
    RedCommitted,
    GreenCommitted,
    PrOpened,
    CiPassed,
    ReviewApproved,
    Merged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Moved { from: State, to: State },
    Ignored { state: State },
}

pub struct Item {
    lane: Lane,
    state: State,
    tracking: Option<Tracking>,
}

/// What a tracked item knows beyond its state: its caps, its PR head and its counts.
struct Tracking {
    caps: Caps,
    head: Option<Sha>,
    rounds: Rounds,
}

impl Item {
    pub fn new(lane: Lane) -> Item {
        Item {
            lane,
            state: State::Queued,
            tracking: None,
        }
    }

    pub fn lane(&self) -> Lane {
        self.lane
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn apply(&mut self, fact: Fact) -> Outcome {
        let from = self.state;
        // A tracked item never moves on a result with no SHA.
        if self.tracking.is_some()
            && matches!(fact, Fact::PrOpened | Fact::CiPassed | Fact::ReviewApproved)
        {
            return Outcome::Ignored { state: from };
        }
        let to = match (self.lane, from, fact) {
            (Lane::Behavior, State::Queued, Fact::Started) => State::Spec,
            (Lane::Mechanical, State::Queued, Fact::Started) => State::Green,
            (Lane::Behavior, State::Spec, Fact::SpecReady) => State::Red,
            (Lane::Behavior, State::Red, Fact::RedCommitted) => State::Green,
            (_, State::Green, Fact::GreenCommitted) => State::Pr,
            (_, State::Pr, Fact::PrOpened) => State::Ci,
            (_, State::Ci, Fact::CiPassed) => State::Review,
            (_, State::Review, Fact::ReviewApproved) => State::Merge,
            (_, State::Merge, Fact::Merged) => State::Done,
            _ => return Outcome::Ignored { state: from },
        };
        self.state = to;
        Outcome::Moved { from, to }
    }
}

/// A git commit id: 40 or 64 hex digits. Equality ignores letter case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sha {
    // Lowercase ASCII hex digits; the tail past `len` stays zero.
    digits: [u8; 64],
    len: u8,
}

impl Sha {
    /// Returns `None` unless `hex` is exactly 40 or 64 ASCII hex digits.
    pub fn parse(hex: &str) -> Option<Sha> {
        let bytes = hex.as_bytes();
        let len: u8 = match bytes.len() {
            40 => 40,
            64 => 64,
            _ => return None,
        };
        if !bytes.iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let mut digits = [0u8; 64];
        for (digit, byte) in digits.iter_mut().zip(bytes) {
            *digit = byte.to_ascii_lowercase();
        }
        Some(Sha { digits, len })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    pub ci: u8,
    pub review: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounds {
    pub ci_failures: u8,
    pub review: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    Head(Sha),
    Ci { sha: Sha, passed: bool },
    Review { sha: Sha, approved: bool },
}

impl Item {
    pub fn tracked(lane: Lane, caps: Caps) -> Item {
        Item {
            lane,
            state: State::Queued,
            tracking: Some(Tracking {
                caps,
                head: None,
                rounds: Rounds {
                    ci_failures: 0,
                    review: 0,
                },
            }),
        }
    }

    pub fn report(&mut self, report: Report) -> Outcome {
        let from = self.state;
        let ignored = Outcome::Ignored { state: from };
        let Some(tracking) = self.tracking.as_mut() else {
            return ignored;
        };
        let to = match (from, report) {
            (
                State::Pr | State::Fix | State::Ci | State::Review | State::Merge,
                Report::Head(sha),
            ) if tracking.head != Some(sha) => {
                tracking.head = Some(sha);
                State::Ci
            }
            (State::Ci, Report::Ci { sha, passed }) if tracking.head == Some(sha) => {
                if passed {
                    tracking.rounds.ci_failures = 0;
                    State::Review
                } else {
                    let count = tracking.rounds.ci_failures.saturating_add(1);
                    tracking.rounds.ci_failures = count;
                    after_failure(count, tracking.caps.ci)
                }
            }
            (State::Review, Report::Review { sha, approved }) if tracking.head == Some(sha) => {
                if approved {
                    State::Merge
                } else {
                    let count = tracking.rounds.review.saturating_add(1);
                    tracking.rounds.review = count;
                    after_failure(count, tracking.caps.review)
                }
            }
            _ => return ignored,
        };
        self.state = to;
        Outcome::Moved { from, to }
    }

    pub fn head(&self) -> Option<Sha> {
        self.tracking.as_ref().and_then(|tracking| tracking.head)
    }

    pub fn rounds(&self) -> Rounds {
        self.tracking.as_ref().map_or(
            Rounds {
                ci_failures: 0,
                review: 0,
            },
            |tracking| tracking.rounds,
        )
    }
}

/// Where a failure sends the item: to a person once the count reached the cap.
fn after_failure(count: u8, cap: u8) -> State {
    if count >= cap {
        State::Waiting
    } else {
        State::Fix
    }
}

// Item 003: `orq run --dry-run`, its types, its two ports and its checks.
use std::fmt;

/// Who does a phase, as `.shipcraft.toml` [roles] names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub agent: String,
    pub model: Option<String>,
    pub effort: Option<String>,
}
impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.agent)?;
        match (&self.model, &self.effort) {
            (Some(model), Some(effort)) => write!(f, " ({model}, effort {effort})"),
            (Some(model), None) => write!(f, " ({model})"),
            (None, Some(effort)) => write!(f, " (effort {effort})"),
            (None, None) => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roles {
    pub red: Option<Role>,
    pub green: Option<Role>,
    pub review: Option<Role>,
}

/// What orq reads of `shipcraft status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectStatus {
    branch: String,
    open_locks: Vec<String>,
}
impl ProjectStatus {
    pub fn new(branch: &str, open_locks: &[&str]) -> ProjectStatus {
        Self {
            branch: branch.into(),
            open_locks: open_locks.iter().map(|s| (*s).into()).collect(),
        }
    }
    pub fn branch(&self) -> &str {
        &self.branch
    }
    /// As status prints them, in its order.
    pub fn open_locks(&self) -> &[String] {
        &self.open_locks
    }
}

/// A refusal: `<by> refused: <what>`, then `Why: …`, then `Next: …`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    by: String,
    what: String,
    text: String,
}
impl Refusal {
    /// orq's own: "<by> refused: <what>\nWhy: <why>\nNext: <next>".
    /// Each line break inside `what`, `why` or `next` becomes a single space (each line
    /// trimmed, blank lines dropped), so the text is always exactly three lines.
    pub fn new(by: &str, what: &str, why: &str, next: &str) -> Refusal {
        let (what, why, next) = (one_line(what), one_line(why), one_line(next));
        Self {
            by: by.into(),
            text: format!("{by} refused: {what}\nWhy: {why}\nNext: {next}"),
            what,
        }
    }
    /// A tool's refusal kept as text. `None` unless the first line is "<by> refused: <what>",
    /// a later line starts with "Why: " and a line after that starts with "Next: ".
    /// Trailing newlines are dropped; nothing else changes.
    pub fn verbatim(text: &str) -> Option<Refusal> {
        let text = text.trim_end_matches(['\n', '\r']);
        let mut lines = text.lines();
        let (by, what) = lines.next()?.split_once(" refused: ")?;
        if by.is_empty() || by.contains(char::is_whitespace) {
            return None;
        }
        lines.by_ref().find(|line| line.starts_with("Why: "))?;
        lines.find(|line| line.starts_with("Next: "))?;
        Some(Self {
            by: by.into(),
            what: what.into(),
            text: text.into(),
        })
    }
    pub fn by(&self) -> &str {
        &self.by
    }
    pub fn what(&self) -> &str {
        &self.what
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
/// The lines of `text`, each trimmed, blank ones dropped, joined by single spaces.
fn one_line(text: &str) -> String {
    text.split(['\n', '\r'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}

/// Port: what orq reads from Shipcraft. Never gains a required method.
pub trait ShipcraftRead {
    /// `Ok(None)` when the project has no `.shipcraft.toml`. Never runs the program.
    fn roles(&self) -> Result<Option<Roles>, ToolError>;
    /// Runs `shipcraft status` in the project.
    fn status(&self) -> Result<ProjectStatus, ToolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSpec {
    id: String,
    title: String,
    lane: Lane,
    interface: Option<String>,
    path: Option<String>,
}
impl ItemSpec {
    pub fn new(id: &str, title: &str, lane: Lane, interface: Option<&str>) -> ItemSpec {
        Self {
            id: id.into(),
            title: title.into(),
            lane,
            interface: interface.map(|text| text.trim().to_owned()),
            path: None,
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn lane(&self) -> Lane {
        self.lane
    }
    /// The section's text, heading excluded, trimmed.
    pub fn interface(&self) -> Option<&str> {
        self.interface.as_deref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemError {
    NotFound { item: String },
    Ambiguous { item: String, paths: Vec<String> },
    Unreadable { path: String, detail: String },
}

/// Port: where items come from (ADR-010). Never gains a required method.
pub trait ItemSource {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    project: String,
    item: ItemSpec,
    status: ProjectStatus,
    red: Option<Role>,
    green: Role,
    review: Option<Role>,
}
impl Plan {
    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    pub fn status(&self) -> &ProjectStatus {
        &self.status
    }
    /// `None` on the mechanical lane, even when set.
    pub fn red(&self) -> Option<&Role> {
        self.red.as_ref()
    }
    pub fn green(&self) -> &Role {
        &self.green
    }
    pub fn review(&self) -> Option<&Role> {
        self.review.as_ref()
    }
}
impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let locks = if self.status.open_locks.is_empty() {
            "none".to_owned()
        } else {
            self.status.open_locks.join(", ")
        };
        let lane = match self.item.lane {
            Lane::Behavior => "behavior",
            Lane::Mechanical => "mechanical",
        };
        writeln!(f, "orq: item {}: {}", self.item.id, self.item.title)?;
        writeln!(
            f,
            "orq: project {}, branch {}, open locks: {locks}",
            self.project, self.status.branch
        )?;
        writeln!(f, "orq: lane {lane}")?;
        match &self.red {
            Some(red) => writeln!(f, "orq: red: {red}")?,
            None => writeln!(f, "orq: red: skipped (mechanical lane)")?,
        }
        writeln!(f, "orq: green: {}", self.green)?;
        match &self.review {
            Some(review) => writeln!(f, "orq: review: {review}")?,
            None => writeln!(
                f,
                "orq: review: not set in .shipcraft.toml (Shipcraft's default applies)"
            )?,
        }
        write!(f, "orq: dry run: no session started")
    }
}

fn tool_refusal(error: ToolError) -> Refusal {
    match error {
        ToolError::Refused(refusal) => refusal,
        ToolError::Missing { program } => Refusal::new(
            "orq",
            &format!("{program} is not installed or not on PATH"),
            "orq reads the project's state through Shipcraft and could not start it",
            "install Shipcraft or put it on PATH, then run again",
        ),
        ToolError::Failed { what, detail } => Refusal::new(
            "orq",
            &format!("{what} failed"),
            &detail,
            &format!("fix {what} and run again"),
        ),
    }
}

fn item_refusal(error: ItemError) -> Refusal {
    match error {
        ItemError::NotFound { item } => Refusal::new(
            "orq",
            &format!("item {item} not found"),
            "no file in docs/items matches it",
            "give the item's id as in docs/items/item-<id>-*.md, or the path to its file",
        ),
        ItemError::Ambiguous { item, paths } => Refusal::new(
            "orq",
            &format!(
                "item {item} matches more than one file: {}",
                paths.join(", ")
            ),
            "an id must name one file",
            "give the path to the item's file instead",
        ),
        ItemError::Unreadable { path, detail } => Refusal::new(
            "orq",
            &format!("item file {path} cannot be read"),
            &detail,
            "fix the item file and run again",
        ),
    }
}

fn missing_role(phase: &str) -> Refusal {
    Refusal::new(
        "orq",
        &format!("no {phase} role in .shipcraft.toml [roles]"),
        &format!("the item's lane needs a {phase} session, and nobody types a role"),
        &format!("set {phase} in .shipcraft.toml [roles], then run again"),
    )
}

/// The checks of `orq run --dry-run`, in the order under Behavior.
pub fn dry_run(
    project: &str,
    item: &str,
    shipcraft: &dyn ShipcraftRead,
    items: &dyn ItemSource,
) -> Result<Plan, Refusal> {
    let roles = shipcraft.roles().map_err(tool_refusal)?.ok_or_else(|| {
        Refusal::new(
            "orq",
            &format!("{project} does not use Shipcraft (no .shipcraft.toml)"),
            "orq runs items only in projects that use Shipcraft",
            "run `shipcraft init` in the project, or name a project that uses Shipcraft",
        )
    })?;
    let status = shipcraft.status().map_err(tool_refusal)?;
    let spec = items.load(item).map_err(item_refusal)?;
    let red = match spec.lane {
        Lane::Behavior => Some(roles.red.ok_or_else(|| missing_role("red"))?),
        Lane::Mechanical => None,
    };
    let green = roles.green.ok_or_else(|| missing_role("green"))?;
    if spec.lane == Lane::Behavior && spec.interface().is_none_or(|text| text.trim().is_empty()) {
        return Err(Refusal::new(
            "orq",
            &format!("item {} has no frozen interface", spec.id),
            "the behavior lane writes the frozen interface in every phase prompt",
            "add a `## Frozen interface` section to the item file",
        ));
    }
    Ok(Plan {
        project: project.into(),
        item: spec,
        status,
        red,
        green,
        review: roles.review,
    })
}

use std::path::{Path, PathBuf};
use std::time::Duration;

/// A phase a session does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Phase {
    Red,
    Green,
}
impl Phase {
    /// "red" or "green": the brief is `.shipcraft/briefs/<name>.md`.
    pub fn name(self) -> &'static str {
        match self {
            Phase::Red => "red",
            Phase::Green => "green",
        }
    }
}

/// The prompt of a phase session, in the order under Behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhasePrompt {
    phase: Phase,
    brief: String,
    id: String,
    title: String,
    item_path: String,
    interface: Option<String>,
    env_names: Vec<String>,
}
impl PhasePrompt {
    /// `brief`: the text of `.shipcraft/briefs/<phase>.md`; `item_path`: the item file, as the caller shows it.
    pub fn new(phase: Phase, brief: &str, item: &ItemSpec, item_path: &str) -> PhasePrompt {
        Self {
            phase,
            brief: brief.trim_end_matches(['\n', '\r']).to_owned(),
            id: item.id().to_owned(),
            title: item.title().to_owned(),
            item_path: item_path.to_owned(),
            interface: item
                .interface()
                .filter(|text| !text.is_empty())
                .map(str::to_owned),
            env_names: Vec::new(),
        }
    }
    /// Names only: each entry is cut at its first `=`; empty ones are dropped; sorted, each once.
    pub fn with_env_names(mut self, names: &[&str]) -> PhasePrompt {
        let mut names: Vec<String> = names
            .iter()
            .map(|entry| entry.split_once('=').map_or(*entry, |(name, _)| name))
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect();
        names.sort();
        names.dedup();
        self.env_names = names;
        self
    }
}
impl fmt::Display for PhasePrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.phase.name();
        let brief_file = format!(".shipcraft/briefs/{name}.md");
        writeln!(
            f,
            "You are the {} session. Follow the phase brief below, for the item after it.",
            name.to_ascii_uppercase()
        )?;
        writeln!(f)?;
        writeln!(f, "----- {brief_file} -----")?;
        writeln!(f, "{}", self.brief)?;
        writeln!(f, "----- end of {brief_file} -----")?;
        writeln!(f)?;
        writeln!(f, "Item {}: {}", self.id, self.title)?;
        writeln!(f, "Item file: {}", self.item_path)?;
        writeln!(f)?;
        match &self.interface {
            Some(interface) => {
                writeln!(
                    f,
                    "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----"
                )?;
                writeln!(f, "{interface}")?;
                writeln!(f, "----- end of frozen interface -----")?;
            }
            None => writeln!(f, "No frozen interface in the item file.")?,
        }
        writeln!(f)?;
        let names = if self.env_names.is_empty() {
            "none".to_owned()
        } else {
            self.env_names.join(", ")
        };
        writeln!(f, "Environment variables (names only): {names}")?;
        write!(f, "Do this phase only, and start no other session.")
    }
}

/// The permission a session runs with. Each agent runner maps it to its agent's own flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermissionMode {
    /// The agent's automatic mode, as item 004 measured it (ADR-009).
    #[default]
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRequest {
    role: Role,
    phase: Phase,
    dir: PathBuf,
    prompt: String,
    timeout: Duration,
    permission: PermissionMode,
}
impl SessionRequest {
    /// Permission mode `Auto`. The accessors return exactly what was given.
    pub fn new(
        role: &Role,
        phase: Phase,
        dir: &Path,
        prompt: &str,
        timeout: Duration,
    ) -> SessionRequest {
        Self {
            role: role.clone(),
            phase,
            dir: dir.into(),
            prompt: prompt.into(),
            timeout,
            permission: PermissionMode::Auto,
        }
    }
    pub fn with_permission(mut self, mode: PermissionMode) -> SessionRequest {
        self.permission = mode;
        self
    }
    pub fn role(&self) -> &Role {
        &self.role
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    pub fn prompt(&self) -> &str {
        &self.prompt
    }
    pub fn timeout(&self) -> Duration {
        self.timeout
    }
    pub fn permission(&self) -> PermissionMode {
        self.permission
    }
}

/// Token counts as the agent reports them, with no conversion. `Default` is all zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    counts: [u64; 5],
}
impl Tokens {
    pub fn new(
        input: u64,
        cache_read: u64,
        cache_write: u64,
        output: u64,
        reasoning: u64,
    ) -> Tokens {
        Self {
            counts: [input, cache_read, cache_write, output, reasoning],
        }
    }
    pub fn input(&self) -> u64 {
        self.counts[0]
    }
    pub fn cache_read(&self) -> u64 {
        self.counts[1]
    }
    pub fn cache_write(&self) -> u64 {
        self.counts[2]
    }
    pub fn output(&self) -> u64 {
        self.counts[3]
    }
    pub fn reasoning(&self) -> u64 {
        self.counts[4]
    }
}

/// How a session ended. Not `Eq`: the cost is a float (never NaN, see `with_cost_usd`).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionEnd {
    exit_code: Option<i32>,
    timed_out: bool,
    final_message: Option<String>,
    error: Option<String>,
    tokens: Tokens,
    cost_usd: Option<f64>,
}
impl SessionEnd {
    /// No final message, no error, zero tokens, no cost.
    pub fn new(exit_code: Option<i32>, timed_out: bool) -> SessionEnd {
        Self {
            exit_code,
            timed_out,
            final_message: None,
            error: None,
            tokens: Tokens::default(),
            cost_usd: None,
        }
    }
    /// Trailing whitespace dropped; empty after that leaves `final_message()` `None`.
    pub fn with_final_message(mut self, text: &str) -> SessionEnd {
        let text = text.trim_end();
        self.final_message = (!text.is_empty()).then(|| text.to_owned());
        self
    }
    /// Trimmed; empty after that leaves `error()` `None`.
    pub fn with_error(mut self, text: &str) -> SessionEnd {
        let text = text.trim();
        self.error = (!text.is_empty()).then(|| text.to_owned());
        self
    }
    pub fn with_tokens(mut self, tokens: Tokens) -> SessionEnd {
        self.tokens = tokens;
        self
    }
    /// Kept only when finite and not negative; otherwise `cost_usd()` is `None`.
    pub fn with_cost_usd(mut self, usd: f64) -> SessionEnd {
        self.cost_usd = (usd.is_finite() && usd >= 0.0).then_some(usd);
        self
    }
    /// As given to `new`.
    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }
    /// As given to `new`.
    pub fn timed_out(&self) -> bool {
        self.timed_out
    }
    pub fn final_message(&self) -> Option<&str> {
        self.final_message.as_deref()
    }
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn tokens(&self) -> Tokens {
        self.tokens
    }
    pub fn cost_usd(&self) -> Option<f64> {
        self.cost_usd
    }
}

/// Port: starts one headless agent session and waits for its end. Never gains a required method.
pub trait AgentRunner {
    /// `Err` only when no process was started; once started, always `Ok`. In the `SessionEnd`,
    /// `exit_code()` is `None` when a signal ended the process (the timeout's kill among them),
    /// and `timed_out()` is true only when the runner's own timeout kill ended the session.
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>;
}

// Item 006: compile-only RED stubs.
impl ItemSpec {
    pub fn with_path(self, _path: &str) -> ItemSpec {
        todo!("item 006 RED stub")
    }
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
}
pub trait VcsRead {
    fn root(&self) -> Result<PathBuf, ToolError>;
    fn current_branch(&self) -> Result<String, ToolError>;
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError>;
    fn changed_paths(&self) -> Result<Vec<String>, ToolError>;
    fn changed_since(&self, base: &str) -> Result<Vec<String>, ToolError>;
    fn is_committed(&self, path: &str) -> Result<bool, ToolError>;
}
pub trait VcsWrite {
    fn create_branch(&self, name: &str) -> Result<(), ToolError>;
    fn stage_all(&self) -> Result<(), ToolError>;
    fn commit(&self, message: &str) -> Result<(), ToolError>;
}
pub trait ShipcraftBriefs {
    fn brief(&self, phase: Phase) -> Result<Option<String>, ToolError>;
}
pub trait ShipcraftRed {
    fn red(&self) -> Result<String, ToolError>;
}
pub struct RunPorts<'a> {
    _marker: std::marker::PhantomData<&'a ()>,
}
impl<'a> RunPorts<'a> {
    pub fn new(
        _shipcraft: &'a dyn ShipcraftRead,
        _briefs: &'a dyn ShipcraftBriefs,
        _red: &'a dyn ShipcraftRed,
        _items: &'a dyn ItemSource,
        _vcs: &'a dyn VcsRead,
        _vcs_write: &'a dyn VcsWrite,
        _agents: &'a dyn AgentRunner,
    ) -> RunPorts<'a> {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RedRun {
    item: ItemSpec,
    branch: String,
    lock: String,
}
impl RedRun {
    pub fn item(&self) -> &ItemSpec {
        &self.item
    }
    pub fn branch(&self) -> &str {
        &self.branch
    }
    pub fn lock(&self) -> &str {
        &self.lock
    }
}
pub fn run_red(
    _project: &str,
    _item: &str,
    _base: &str,
    _timeout: Duration,
    _ports: &RunPorts<'_>,
    _progress: &mut dyn FnMut(&str),
) -> Result<RedRun, Refusal> {
    todo!("item 006 RED stub")
}
