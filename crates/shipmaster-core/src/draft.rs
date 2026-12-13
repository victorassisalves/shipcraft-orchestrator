//! Item 049: a draft GREEN beside the RED, in its own worktree, and the block's join.
use crate::{
    AttemptResult, DraftJoin, GreenPorts, JoinOutcome, Phase, PhasePrompt, Refusal, Role, RunEvent,
    SessionEnd, SessionRequest, ToolError, error_detail, session_how,
};
use std::{
    fmt,
    path::{Path, PathBuf},
    time::Duration,
};

/// Item 049: the draft's readings file, at the top of its checkout.
pub const READINGS_FILE: &str = "orq-readings.md";

/// Item 049: the draft rules of a draft GREEN prompt, in order.
pub const DRAFT_LINES: [&str; 5] = [
    "Draft rules (item 049): you are the GREEN that starts beside the RED. The RED session writes this item's tests at the same time, in another checkout, and no RED commit exists yet.",
    "- Work in this checkout, a worktree at the commit the RED starts from. No lock and no locked test exist yet, and you read none: write the product code the item file and the interface ask for. You may prepare this checkout as the project does (install, build), never linking it to another checkout, and write tests to check your code; run only the tests of what you change, not the whole suite. The join drops every change at a path the RED's lock lists.",
    "- Do not commit, do not run shipcraft, do not change the item file or any submodule, and do not read or change any other checkout of this repository. The brief's steps that need a RED commit or a lock (start from the RED commit, run the locked tests, report a wrong test, commit) are for the GREEN session that continues after the join, not for you.",
    "- Write each reading of the item file you had to choose in orq-readings.md at the top of this checkout, one per line, each starting with \"- \", and end with them as your report.",
    "- Leave every change uncommitted in this checkout. Once you have ended and the RED commit exists, shipmaster lays your changes over it, and a new GREEN session continues there with your readings and the RED's report.",
];

/// Item 049: the line after every GREEN prompt of a `--draft` run that has no join note.
pub const RED_START_LINE: &str =
    "You start from the RED commit: this checkout is at it (item 049).";

/// The first line of a draft GREEN prompt.
pub(crate) const DRAFT_FIRST_LINE: &str = "You are a draft GREEN session. Follow the GREEN brief below, for the item after it, and the draft rules after the item, which come first where they differ.";

/// Port: the draft session, beside the RED (item 049). Never gains a required method.
pub trait DraftRunner {
    /// Item 050: whether a session whose session file is in `session_dir` still runs.
    fn live_at(&self, session_dir: &Path) -> Result<Option<crate::LiveSession>, ToolError> {
        let _ = session_dir;
        Ok(None)
    }
    /// Hands the session to a runner and returns without waiting for it; `Err` when it cannot.
    /// A session that then fails to start ends `wait` with that `Err`.
    fn start(&self, request: &SessionRequest) -> Result<(), ToolError>;
    /// Waits for the started session's end.
    fn wait(&self) -> Result<SessionEnd, ToolError>;
    /// Stops the started session, if any; `start` and `wait` then return `Err`.
    fn stop(&self);
}

/// Port: the draft's own checkout and the block's join (item 049). Never gains a required
/// method. Paths are as `VcsRead::changed_paths` lists them.
pub trait DraftTree {
    /// Item 050: the git dir of the worktree at `path`; `Ok(None)`: none to give.
    fn git_dir_at(&self, path: &Path) -> Result<Option<PathBuf>, ToolError> {
        let _ = path;
        Ok(None)
    }
    fn main_checkout(&self) -> Result<PathBuf, ToolError>;
    fn add_detached(&self, path: &Path) -> Result<(), ToolError>;
    fn head_at(&self, path: &Path) -> Result<String, ToolError>;
    /// HEAD's parents in `path`, full ids, in order.
    fn parents_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn changed_at(&self, path: &Path) -> Result<Vec<String>, ToolError>;
    fn readings(&self, path: &Path) -> Result<Option<String>, ToolError>;
    /// `git add -A` in `path`; the staged paths against `start`, sorted. `Err` on a submodule.
    fn stage_at(&self, path: &Path, start: &str) -> Result<Vec<String>, ToolError>;
    /// `from`'s staged diff against `start`, without `excludes`, applied in `to` with
    /// `git apply --3way`; the paths left with conflict entries, sorted.
    fn lay_over(
        &self,
        from: &Path,
        start: &str,
        to: &Path,
        excludes: &[String],
    ) -> Result<Vec<String>, ToolError>;
    fn remove_forced(&self, path: &Path) -> Result<(), ToolError>;
}

/// Port: the paths a lock lists (item 049). Never gains a required method.
pub trait LockFiles {
    /// `files`' keys of the lock at `lock` (relative to the project), sorted.
    fn lock_files(&self, lock: &str) -> Result<Vec<String>, ToolError>;
}

/// Item 049: which of the draft's staged paths the join lays over the RED commit (`kept`)
/// and which it leaves out (`left`), each in the order of `changed`.
pub fn join_paths(changed: &[String], protected: &[String]) -> (Vec<String>, Vec<String>) {
    let protected: Vec<String> = protected.iter().map(|p| p.to_ascii_lowercase()).collect();
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    for path in changed {
        let folded = path.to_ascii_lowercase();
        let out = protected.contains(&folded)
            || folded == ".shipcraft"
            || folded.starts_with(".shipcraft/")
            || folded == READINGS_FILE
            || folded == crate::WRONG_TEST_FILE;
        if out {
            left.push(path.clone());
        } else {
            kept.push(path.clone());
        }
    }
    (kept, left)
}

/// Every control character dropped.
fn no_controls(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// A list of paths as the note and the kept line write it.
pub(crate) fn path_list(paths: &[String]) -> String {
    if paths.is_empty() {
        return "none".to_owned();
    }
    let shown: Vec<String> = paths.iter().take(50).map(|p| no_controls(p)).collect();
    let mut list = shown.join(", ");
    if paths.len() > 50 {
        list.push_str(&format!(", and {} more", paths.len() - 50));
    }
    list
}

/// The readings or the RED's report, as the note writes them (Behavior's six steps).
fn quoted(text: Option<&str>) -> String {
    const MAX: usize = 8192;
    let text: String = text
        .unwrap_or("")
        .chars()
        .filter(|c| *c == '\t' || *c == '\n' || !c.is_control())
        .collect();
    let text = text.trim_end_matches(['\n', ' ']);
    if text.is_empty() {
        return "none written".to_owned();
    }
    let cut = text.len() > MAX;
    let text = if cut {
        let mut end = MAX;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        &text[..end]
    } else {
        text
    };
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            if line.is_empty() {
                "|".to_owned()
            } else {
                format!("| {line}")
            }
        })
        .collect();
    if cut {
        lines.push(format!("(cut at {MAX} bytes)"));
    }
    lines.join("\n")
}

/// Item 049: the note after the first joined GREEN's prompt. `Display` writes Behavior's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinNote {
    joined: String,
    conflicts: String,
    left_out: String,
    readings: String,
    red_report: String,
}
impl JoinNote {
    pub fn new(
        joined: &[String],
        conflicts: &[String],
        left_out: &[String],
        readings: Option<&str>,
        red_report: Option<&str>,
    ) -> JoinNote {
        Self {
            joined: path_list(joined),
            conflicts: path_list(conflicts),
            left_out: path_list(left_out),
            readings: quoted(readings),
            red_report: quoted(red_report),
        }
    }
}
impl fmt::Display for JoinNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "----- join of the draft (item 049) -----")?;
        writeln!(
            f,
            "You start from the RED commit. A draft GREEN session wrote code from the item file beside the RED session, without seeing the tests; shipmaster laid its changes over the RED commit with git apply --3way, as the AGENTS.md block says. They are not committed: git status lists them, and git diff HEAD shows them."
        )?;
        writeln!(
            f,
            "The locked tests decide. Where the draft's code, one of its readings or one of the RED's differs from a locked test, change the code; if a locked test is wrong, report it as your brief says."
        )?;
        writeln!(
            f,
            "Every joined change is now yours: resolve each conflict left marked, commit what you keep and drop the rest. shipmaster refuses a GREEN that commits and leaves changes beside its commit."
        )?;
        writeln!(f, "Laid over the RED commit: {}", self.joined)?;
        writeln!(f, "Left marked as a conflict: {}", self.conflicts)?;
        writeln!(
            f,
            "Left out (locked by the RED, the item file or shipmaster's own): {}",
            self.left_out
        )?;
        writeln!(f, "The draft's readings ({READINGS_FILE}):")?;
        writeln!(f, "{}", self.readings)?;
        writeln!(f, "The RED session's report:")?;
        writeln!(f, "{}", self.red_report)?;
        write!(f, "----- end of the join -----")
    }
}

impl PhasePrompt {
    /// Item 049: a draft GREEN's prompt (Behavior). Changes nothing on a RED or fix prompt.
    pub fn with_draft(mut self) -> PhasePrompt {
        if self.phase == Phase::Green {
            self.draft = true;
        }
        self
    }
}

/// The draft's three ports.
#[derive(Clone, Copy)]
pub(crate) struct DraftPorts<'a> {
    runner: &'a dyn DraftRunner,
    tree: &'a dyn DraftTree,
    locks: &'a dyn LockFiles,
}

impl<'a> GreenPorts<'a> {
    /// Item 049: the draft beside the RED and the join (opt-in). Without it, nothing changes.
    pub fn with_draft(
        self,
        runner: &'a dyn DraftRunner,
        tree: &'a dyn DraftTree,
        locks: &'a dyn LockFiles,
    ) -> GreenPorts<'a> {
        Self {
            draft: Some(DraftPorts {
                runner,
                tree,
                locks,
            }),
            ..self
        }
    }
}

/// A draft whose session was started: its folder `F` and its start commit.
#[derive(Debug, Clone)]
pub(crate) struct Started {
    dir: PathBuf,
    start: String,
}

/// What the join left for the GREEN that follows it.
pub(crate) enum Joined {
    /// The note for the GREEN's prompt, and the paths the join left out.
    Laid { note: String, left: Vec<String> },
    /// No join: the GREEN starts from the RED commit alone.
    Skipped,
}

/// The kept line.
fn kept(dir: &Path, reason: &str, progress: &mut dyn FnMut(&RunEvent)) {
    let f = no_controls(&dir.display().to_string());
    progress(&RunEvent::Line(format!(
        "shipmaster: draft: kept {f}: {reason}; remove it with git worktree remove --force {f} once no process works in it and you no longer need its work"
    )));
}

/// The GREEN's role and the item's prompt parts, for the draft's request.
pub(crate) struct DraftAsk<'r> {
    pub(crate) role: &'r Role,
    pub(crate) prompt: String,
    pub(crate) id: &'r str,
    pub(crate) timeout: Duration,
}

impl DraftPorts<'_> {
    /// The draft's start (Behavior's steps 1 to 7); `Err` is the `not started` line's
    /// detail, already printed, when no draft runs.
    pub(crate) fn start(
        &self,
        ask: &DraftAsk<'_>,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<Started, String> {
        match self.try_start(ask, progress) {
            Ok(started) => {
                progress(&RunEvent::Line(format!(
                    "shipmaster: draft started: {} in {}",
                    ask.role,
                    no_controls(&started.dir.display().to_string())
                )));
                Ok(started)
            }
            Err(detail) => {
                not_started(&detail, progress);
                Err(detail)
            }
        }
    }

    fn try_start(
        &self,
        ask: &DraftAsk<'_>,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<Started, String> {
        let main = self.tree.main_checkout().map_err(|e| error_detail(&e))?;
        let mut name = main.file_name().unwrap_or_default().to_os_string();
        name.push(".orq");
        let beside = main.parent().unwrap_or(&main);
        let dir = crate::paths::join(
            &crate::paths::join(beside, name),
            format!("draft-{}", ask.id),
        );
        if let Err(e) = self.tree.add_detached(&dir) {
            return Err(self.probe(&dir, &e));
        }
        let start = self.tree.head_at(&dir).and_then(|start| {
            // Item 050: the draft's session file goes in its worktree's own git dir.
            let session_dir = self.tree.git_dir_at(&dir)?;
            let mut request =
                SessionRequest::new(ask.role, Phase::Green, &dir, &ask.prompt, ask.timeout);
            if let Some(session_dir) = &session_dir {
                request = request.with_session_dir(session_dir);
            }
            self.runner.start(&request).map(|()| start)
        });
        match start {
            Ok(start) => Ok(Started { dir, start }),
            Err(e) => {
                self.remove(&dir, progress);
                Err(error_detail(&e))
            }
        }
    }

    /// Item 050: the detail of a failed `add_detached`, with what the session file of an
    /// earlier draft at `dir` says. Never stops that session.
    fn probe(&self, dir: &Path, error: &ToolError) -> String {
        let detail = error_detail(error);
        let Ok(Some(session_dir)) = self.tree.git_dir_at(dir) else {
            return detail;
        };
        match self.runner.live_at(&session_dir) {
            Ok(Some(live)) => {
                let pgid = live.pgid();
                format!(
                    "{detail}; a draft session of an earlier shipmaster run may still run in it (process group {pgid}): check it with pgrep -l -g {pgid}"
                )
            }
            Ok(None) => detail,
            Err(e) => format!(
                "{detail}; its session file cannot be read: {}",
                error_detail(&e)
            ),
        }
    }

    /// The removal of `F`.
    fn remove(&self, dir: &Path, progress: &mut dyn FnMut(&RunEvent)) {
        let f = no_controls(&dir.display().to_string());
        match self.tree.remove_forced(dir) {
            Ok(()) => progress(&RunEvent::Line(format!("shipmaster: draft: removed {f}"))),
            Err(e) => progress(&RunEvent::Line(format!(
                "shipmaster: draft: could not remove {f}: {}; once no process works in it (lsof -t +d {f} prints nothing), remove it with git worktree remove --force {f}",
                error_detail(&e)
            ))),
        }
    }

    /// A refusal before the join: the draft stopped, `F` kept.
    pub(crate) fn stop(&self, started: &Started, progress: &mut dyn FnMut(&RunEvent)) {
        self.runner.stop();
        progress(&RunEvent::Line("shipmaster: draft: stopped".to_owned()));
        kept(&started.dir, STOPPED, progress);
    }

    /// The join (Behavior's steps 1 to 7). `Err` only when the apply failed.
    /// Item 050: also gives the draft's end row's facts.
    pub(crate) fn join(
        &self,
        started: &Started,
        at: &JoinAt<'_>,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> (Result<Joined, Refusal>, DraftEnd) {
        progress(&RunEvent::DraftWait);
        let mut seen = Seen::default();
        let laid = match self.ready(started, at, progress, &mut seen) {
            Ok(laid) => laid,
            Err(reason) => {
                progress(&RunEvent::Line(format!(
                    "shipmaster: join: skipped: {reason}; the GREEN starts from the RED commit alone"
                )));
                kept(&started.dir, "the join was skipped", progress);
                let join = DraftJoin::new(JoinOutcome::Skipped).with_reason(&reason);
                return (Ok(Joined::Skipped), seen.end(join));
            }
        };
        let (result, join) = self.lay(started, at, laid, progress);
        (result, seen.end(join))
    }

    /// The join's apply and its line, with the join's facts whatever the answer.
    fn lay(
        &self,
        started: &Started,
        at: &JoinAt<'_>,
        laid: Ready,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> (Result<Joined, Refusal>, DraftJoin) {
        let Ready {
            staged,
            protected,
            readings,
        } = laid;
        let (kept_paths, left) = join_paths(&staged, &protected);
        let mut excludes = protected.clone();
        for path in &left {
            if !protected.contains(path) {
                excludes.push(path.clone());
            }
        }
        let conflicts = match self
            .tree
            .lay_over(&started.dir, &started.start, at.root, &excludes)
        {
            Ok(conflicts) => conflicts,
            Err(e) => {
                let f = no_controls(&started.dir.display().to_string());
                let branch = at.branch;
                let join = DraftJoin::new(JoinOutcome::ApplyFailed).with_reason(&error_detail(&e));
                let refusal = crate::deadline_coded(
                    e.timed_out(),
                    Refusal::new(
                        "shipmaster",
                        &format!(
                            "shipmaster could not lay the draft's changes over the RED commit on {branch}"
                        ),
                        &format!(
                            "{}; git apply --3way may have left changes or conflict entries in {}",
                            error_detail(&e),
                            no_controls(&at.root.display().to_string())
                        ),
                        &format!(
                            "check git status on {branch} and set aside or drop what the join left there, then run shipmaster run again, which resumes at the GREEN; the draft stays at {f}: remove it with git worktree remove --force {f} when you no longer need it"
                        ),
                    ),
                );
                return (Err(refusal), join);
            }
        };
        progress(&RunEvent::Line(format!(
            "shipmaster: join: {} path(s) laid over the RED commit, {} left marked as a conflict, {} left out",
            kept_paths.len(),
            conflicts.len(),
            left.len()
        )));
        let note = JoinNote::new(
            &kept_paths,
            &conflicts,
            &left,
            readings.as_deref(),
            at.red_report,
        )
        .to_string();
        let join = DraftJoin::new(JoinOutcome::Laid).with_counts(
            count(kept_paths.len()),
            count(conflicts.len()),
            count(left.len()),
        );
        (Ok(Joined::Laid { note, left }), join)
    }

    /// The join's conditions and reads, in order; `Err` is the skip's reason.
    fn ready(
        &self,
        started: &Started,
        at: &JoinAt<'_>,
        progress: &mut dyn FnMut(&RunEvent),
        seen: &mut Seen,
    ) -> Result<Ready, String> {
        let (dir, start, root) = (&started.dir, started.start.as_str(), at.root);
        let f = no_controls(&dir.display().to_string());
        let r = no_controls(&root.display().to_string());
        let end = self.runner.wait().map_err(|e| {
            format!(
                "the draft session could not be waited for: {}",
                error_detail(&e)
            )
        })?;
        seen.session = Some(end.clone());
        let how = session_how(&end, at.timeout);
        progress(&RunEvent::Line(format!("shipmaster: draft ended: {how}")));
        if end.timed_out() || end.exit_code() != Some(0) {
            return Err(format!("the draft session ended: {how}"));
        }
        let draft =
            |e: ToolError| format!("shipmaster cannot read the draft: {}", error_detail(&e));
        let head = self.tree.head_at(dir).map_err(draft)?;
        if head != start {
            return Err(format!(
                "the draft session committed: HEAD of {f} is {}, not {start}",
                no_controls(&head)
            ));
        }
        let parents = self.tree.parents_at(root).map_err(|e| {
            format!(
                "shipmaster cannot read the RED commit: {}",
                error_detail(&e)
            )
        })?;
        if parents.len() != 1 || parents[0] != start {
            let list = if parents.is_empty() {
                "none".to_owned()
            } else {
                no_controls(&parents.join(", "))
            };
            return Err(format!(
                "the RED commit's parents are {list}, not {start} alone"
            ));
        }
        let changed = self
            .tree
            .changed_at(root)
            .map_err(|e| format!("shipmaster cannot read {r}: {}", error_detail(&e)))?;
        if !changed.is_empty() {
            return Err(format!(
                "{r} has {} changed path(s) beside the RED commit",
                changed.len()
            ));
        }
        let readings = self.tree.readings(dir).map_err(draft)?;
        seen.readings.clone_from(&readings);
        let mut protected = self.locks.lock_files(at.lock).map_err(|e| {
            format!(
                "shipmaster cannot read lock {}: {}",
                no_controls(at.lock),
                error_detail(&e)
            )
        })?;
        let staged = self.tree.stage_at(dir, start).map_err(draft)?;
        protected.push(at.path.to_owned());
        Ok(Ready {
            staged,
            protected,
            readings,
        })
    }

    /// After the joined GREEN's steps (Behavior's step 8).
    pub(crate) fn after_green(
        &self,
        started: &Started,
        committed: bool,
        left: &[String],
        progress: &mut dyn FnMut(&RunEvent),
    ) {
        if !committed {
            kept(&started.dir, "no GREEN commit after the join", progress);
            return;
        }
        let other: Vec<String> = left
            .iter()
            .filter(|p| !p.eq_ignore_ascii_case(READINGS_FILE))
            .cloned()
            .collect();
        if other.is_empty() {
            self.remove(&started.dir, progress);
        } else {
            kept(
                &started.dir,
                &format!("the join left out {}", path_list(&other)),
                progress,
            );
        }
    }
}

/// What the join reads of the run.
pub(crate) struct JoinAt<'j> {
    pub(crate) root: &'j Path,
    pub(crate) branch: &'j str,
    pub(crate) lock: &'j str,
    pub(crate) path: &'j str,
    pub(crate) timeout: Duration,
    pub(crate) red_report: Option<&'j str>,
}

struct Ready {
    staged: Vec<String>,
    protected: Vec<String>,
    readings: Option<String>,
}

/// Item 050: what the join saw of the draft, for its end row.
#[derive(Default)]
struct Seen {
    /// The session's end, after a successful `wait`.
    session: Option<SessionEnd>,
    /// The draft's readings, once read.
    readings: Option<String>,
}
impl Seen {
    fn end(self, join: DraftJoin) -> DraftEnd {
        let result = match &self.session {
            Some(end) if !end.timed_out() && end.exit_code() == Some(0) => AttemptResult::Ok,
            _ => AttemptResult::Failed,
        };
        DraftEnd {
            result,
            session: self.session,
            join,
            readings: self.readings,
        }
    }
}

/// A count of paths, as the end row holds it.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The `not started` line.
pub(crate) fn not_started(detail: &str, progress: &mut dyn FnMut(&RunEvent)) {
    progress(&RunEvent::Line(format!(
        "shipmaster: draft: not started: {detail}; the GREEN starts after the RED, as without --draft"
    )));
}

/// Item 050: the facts of a draft's end row in this run.
pub(crate) struct DraftEnd {
    pub(crate) result: AttemptResult,
    pub(crate) session: Option<SessionEnd>,
    pub(crate) join: DraftJoin,
    /// The readings the join read, to keep before the row.
    pub(crate) readings: Option<String>,
}
impl DraftEnd {
    /// A draft that did not start: `failed`, with the `not started` line's detail.
    pub(crate) fn not_started(detail: &str) -> DraftEnd {
        DraftEnd {
            result: AttemptResult::Failed,
            session: None,
            join: DraftJoin::new(JoinOutcome::NotStarted).with_reason(detail),
            readings: None,
        }
    }
    /// A draft stopped by a refusal before the join.
    pub(crate) fn stopped() -> DraftEnd {
        DraftEnd {
            result: AttemptResult::Interrupted,
            session: None,
            join: DraftJoin::new(JoinOutcome::Stopped).with_reason(STOPPED),
            readings: None,
        }
    }
}

/// The reason of a draft stopped before the join.
const STOPPED: &str = "the run stopped before the join";
