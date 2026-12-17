//! Item 017: `orq run --worktree`, which runs an item in its own linked git worktree
//! `<main checkout>.orq/item-<id>`, and removes it after the merge when nothing would be lost.
use crate::resume::clean;
use crate::*;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, PartialEq, Eq)]
/// One record of `git worktree list --porcelain`.
pub struct WorktreeEntry {
    path: PathBuf,
    head: Option<Sha>,
    branch: Option<String>,
    prunable: bool,
    locked: Option<String>,
}
impl WorktreeEntry {
    pub fn new(path: &Path) -> Self {
        Self {
            path: path.into(),
            head: None,
            branch: None,
            prunable: false,
            locked: None,
        }
    }
    pub fn with_head(mut self, head: Sha) -> Self {
        self.head = Some(head);
        self
    }
    pub fn with_branch(mut self, branch: &str) -> Self {
        self.branch = Some(branch.into());
        self
    }
    pub fn with_prunable(mut self) -> Self {
        self.prunable = true;
        self
    }
    pub fn with_locked(mut self, reason: &str) -> Self {
        self.locked = Some(reason.into());
        self
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn head(&self) -> Option<Sha> {
        self.head
    }
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }
    pub fn prunable(&self) -> bool {
        self.prunable
    }
    pub fn locked(&self) -> Option<&str> {
        self.locked.as_deref()
    }
}
/// Port: the repository's worktrees. Never gains a required method.
pub trait Worktrees {
    /// Every record, in git's order; the first is the main worktree.
    fn list(&self) -> Result<Vec<WorktreeEntry>, ToolError>;
    /// A new worktree at `path` with `branch`: a new branch from the tip of the branch `from`,
    /// or, with `None`, the existing `branch`. Nothing may exist at `path`.
    fn add(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<(), ToolError>;
    /// Removes a worktree with no untracked or modified file, never forcing; then its parent
    /// folder, only when that folder is empty.
    fn remove(&self, path: &Path) -> Result<(), ToolError>;
    /// The worktree's own git dir, absolute.
    fn worktree_git_dir(&self, path: &Path) -> Result<PathBuf, ToolError>;
    /// Deletes `refs/heads/<branch>` only while it points at `at`.
    fn delete_branch(&self, branch: &str, at: &Sha) -> Result<(), ToolError>;
    /// Whether the tip of the branch `branch` holds the file `path` (relative to the top folder).
    fn holds(&self, branch: &str, path: &str) -> Result<bool, ToolError>;
    /// Item 060: `path` with its parent folder's symlinks resolved, joined with its last part,
    /// which is never followed; `path` unchanged when the parent cannot be resolved. Two paths
    /// name the same worktree folder when their results are equal. Never fails and runs no git.
    /// The default is `path`.
    fn resolve(&self, path: &Path) -> PathBuf {
        path.to_path_buf()
    }
    /// Item 151: whether the folder `path` is there. Git never lists a locked record as
    /// prunable, even when its folder is gone. Never fails and runs no git. The default is `true`.
    fn present(&self, _path: &Path) -> bool {
        true
    }
}
/// What `ItemCheckout::run` runs: built by `run_in_worktree` only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRun {
    dir: String,
    item: String,
    base: String,
    isolated: bool,
}
impl CheckoutRun {
    fn new(dir: &str, item: &str, base: &str, isolated: bool) -> CheckoutRun {
        Self {
            dir: dir.into(),
            item: item.into(),
            base: base.into(),
            isolated,
        }
    }
    /// The checkout: `W`, or the project as given (choice 4, row 6).
    pub fn dir(&self) -> &str {
        &self.dir
    }
    /// What the inner run loads: in `W`, the item's id when the argument is an id, else the item
    /// file's path relative to the project; in the project (row 6), the argument as given.
    pub fn item(&self) -> &str {
        &self.item
    }
    /// `run_in_worktree`'s `base`.
    pub fn base(&self) -> &str {
        &self.base
    }
    /// True only for orq's own worktree `W`.
    pub fn isolated(&self) -> bool {
        self.isolated
    }
}
/// Port: runs the item in one checkout and returns what `run_with_fixes` returns there.
pub trait ItemCheckout {
    fn run(&self, run: &CheckoutRun, progress: &mut dyn FnMut(&str)) -> Result<ItemRun, Refusal>;
    /// Item 079: `run` with typed events; by default each line of `run` is a `RunEvent::Line`.
    fn run_events(
        &self,
        run: &CheckoutRun,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<ItemRun, Refusal> {
        self.run(run, &mut |line| progress(&RunEvent::Line(line.to_owned())))
    }
}
/// The ports of `run_in_worktree`.
pub struct WorktreePorts<'a> {
    items: &'a dyn ItemSource,
    vcs: &'a dyn VcsRead,
    trees: &'a dyn Worktrees,
    lock: &'a dyn RunLock,
    wall: &'a dyn WallClock,
    checkout: &'a dyn ItemCheckout,
}
impl<'a> WorktreePorts<'a> {
    pub fn new(
        items: &'a dyn ItemSource,
        vcs: &'a dyn VcsRead,
        trees: &'a dyn Worktrees,
        lock: &'a dyn RunLock,
        wall: &'a dyn WallClock,
        checkout: &'a dyn ItemCheckout,
    ) -> Self {
        Self {
            items,
            vcs,
            trees,
            lock,
            wall,
            checkout,
        }
    }
}

/// `orq run --worktree` without `--dry-run`, each event printed as its line.
pub fn run_in_worktree(
    project: &str,
    item: &str,
    base: &str,
    ports: &WorktreePorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    run_in_worktree_events(project, item, base, ports, &mut |event| {
        progress(&event.to_string())
    })
}

/// `orq run --worktree` without `--dry-run`, in the order under item 017's Behavior, reporting
/// typed events (item 079).
pub fn run_in_worktree_events(
    project: &str,
    item: &str,
    base: &str,
    ports: &WorktreePorts<'_>,
    progress: &mut dyn FnMut(&RunEvent),
) -> Result<ItemRun, Refusal> {
    let before = Stage::BeforeBranch;
    // 1. The item, its file and its branch.
    let spec = ports.items.load(item).map_err(item_refusal)?;
    let (path, branch) = item_branch(&spec)?;
    // 2. The project's top folder.
    let root = ports.vcs.root().map_err(|e| before.tool(e))?;
    // 3. The worktrees; `W` sits beside the main one.
    let records = ports.trees.list().map_err(|e| before.tool(e))?;
    let main = records.first().ok_or_else(|| {
        Refusal::new(
            "shipmaster",
            "git worktree list failed",
            "git listed no worktree",
            "fix what git worktree list reported, then run again",
        )
    })?;
    let mut folder = main.path().as_os_str().to_owned();
    folder.push(".orq");
    let at = crate::paths::join(Path::new(&folder), format!("item-{}", spec.id()));
    // Item 060: `W` resolved once; a record is `W` when its path is `W` or resolves the same.
    let resolved = ports.trees.resolve(&at);
    let tree = Tree {
        ports,
        project,
        id: spec.id(),
        base,
        at,
        resolved,
        branch,
    };
    // 4. Choice 4's rows 2 to 9.
    let added = match tree.row(&records, &root)? {
        Row::Reuse => {
            progress(&RunEvent::WorktreeReused {
                worktree: tree.w(),
                branch: tree.b(),
            });
            None
        }
        Row::Project => {
            progress(&RunEvent::Line(format!(
                "shipmaster: {} is checked out in {}; shipmaster run goes on there, without a worktree",
                tree.b(),
                clean(&root.display().to_string())
            )));
            let run = CheckoutRun::new(project, item, base, false);
            return ports.checkout.run_events(&run, progress);
        }
        // 5. The add.
        Row::Add => Some(tree.add(path, &root, progress)?),
    };
    // 6. The run in `W`: an id goes as the item's id; a path goes as the loaded file's path
    // relative to the project, the same in `W` (item 003: an id neither contains `/` nor ends
    // in `.md`).
    let by_path = item.contains('/') || item.ends_with(".md");
    let inner = match spec.path() {
        Some(path) if by_path => path,
        _ => spec.id(),
    };
    let run = CheckoutRun::new(&tree.at.to_string_lossy(), inner, base, true);
    match ports.checkout.run_events(&run, progress) {
        Ok(run) => {
            // 7. The removal after the merge.
            progress(&tree.after_merge(run.head()));
            Ok(run)
        }
        Err(refusal) => {
            // 8. The removal of what this run made, or the kept line.
            progress(&tree.after_refusal(added));
            Err(refusal)
        }
    }
}

/// Which of choice 4's rows the item's branch is in, once the refusing rows are past.
enum Row {
    /// Row 5: the branch at `W`.
    Reuse,
    /// Row 6: the branch checked out in the project's top folder (the old layout).
    Project,
    /// Rows 8 and 9: no record has the branch.
    Add,
}

/// What step 5 made: whether it made the branch too, and the commit `W` started at, when the
/// list after the add showed it.
struct Added {
    fresh: bool,
    start: Option<Sha>,
}

/// The names of one `run_in_worktree`: the project and base as given, the item's id and
/// branch, and `W`.
struct Tree<'t, 'p> {
    ports: &'t WorktreePorts<'p>,
    project: &'t str,
    id: &'t str,
    base: &'t str,
    at: PathBuf,
    /// `W` through `Worktrees::resolve` (item 060).
    resolved: PathBuf,
    branch: String,
}
impl Tree<'_, '_> {
    /// Whether a record's path names `W`: it is `W`, or it resolves to what `W` resolves to.
    fn is_w(&self, path: &Path) -> bool {
        path == self.at || self.ports.trees.resolve(path) == self.resolved
    }
    /// `W`, as lines and refusals write it.
    fn w(&self) -> String {
        clean(&self.at.display().to_string())
    }
    /// The branch, as lines and refusals write it.
    fn b(&self) -> String {
        clean(&self.branch)
    }
    /// `orq run <project> <id> --worktree`, as lines and refusals write it.
    fn again(&self) -> String {
        format!(
            "shipmaster run {} {} --worktree",
            clean(self.project),
            self.id
        )
    }

    /// Choice 4's rows 2 to 9, in order; the refusing rows are refused here.
    fn row(&self, records: &[WorktreeEntry], root: &Path) -> Result<Row, Refusal> {
        let (w, b, again) = (self.w(), self.b(), self.again());
        let mine = records
            .iter()
            .find(|record| record.branch() == Some(self.branch.as_str()));
        if let Some(record) = mine {
            let at = if self.is_w(record.path()) {
                w.clone()
            } else {
                clean(&record.path().display().to_string())
            };
            if let Some(reason) = record.locked() {
                let reason = if reason.is_empty() {
                    "no reason given".to_owned()
                } else {
                    clean(reason)
                };
                return Err(Refusal::new(
                    "shipmaster",
                    &format!("the worktree of {b} is locked ({reason}): {at}"),
                    "git refuses to remove or reuse a locked worktree, and the reason initializing means a git worktree add was cut short",
                    &format!(
                        "if the reason is initializing, run git worktree unlock {at} && git worktree remove --force {at} ({b} and its commits stay), then run {again} again; otherwise ask whoever locked it"
                    ),
                ));
            }
            if record.prunable() {
                return Err(Refusal::new(
                    "shipmaster",
                    &format!("the worktree of {b} is gone: {at}"),
                    &format!(
                        "its folder was deleted, and git still lists it, so git refuses to check {b} out anywhere else"
                    ),
                    &format!(
                        "run git worktree remove {at} (the folder is already gone; it drops only this record, and {b} and its commits stay), then run {again} again"
                    ),
                ));
            }
        }
        if let Some(other) = records
            .iter()
            .find(|record| record.branch() != Some(&self.branch) && self.is_w(record.path()))
        {
            let holds = match other.branch() {
                Some(name) => clean(name),
                None => "a detached HEAD".to_owned(),
            };
            return Err(Refusal::new(
                "shipmaster",
                &format!("{w} is a worktree of {holds}, not of {b}"),
                &format!(
                    "shipmaster makes item {}'s worktree at {w}, and git keeps that folder for another checkout",
                    self.id
                ),
                &format!(
                    "keep or move any work in {w} (git -C {w} status, git -C {w} log), then run git worktree remove {w} and {again} again"
                ),
            ));
        }
        let Some(record) = mine else {
            return Ok(Row::Add);
        };
        if self.is_w(record.path()) {
            return Ok(Row::Reuse);
        }
        if record.path() == root {
            return Ok(Row::Project);
        }
        let x = clean(&record.path().display().to_string());
        Err(Refusal::new(
            "shipmaster",
            &format!("{b} is checked out in {x}"),
            &format!(
                "shipmaster run --worktree runs an item in the project checkout given or in its own worktree {w}, never in another checkout"
            ),
            &format!(
                "run shipmaster run {x} {} --worktree to go on there, or switch {x} to another branch, then run {again} again",
                self.id
            ),
        ))
    }

    /// Step 5: the item file's checks (choice 13), then `git worktree add`, its line, and the
    /// commit `W` starts at.
    fn add(
        &self,
        path: &str,
        root: &Path,
        progress: &mut dyn FnMut(&RunEvent),
    ) -> Result<Added, Refusal> {
        let before = Stage::BeforeBranch;
        let (vcs, trees) = (self.ports.vcs, self.ports.trees);
        let (w, b, again) = (self.w(), self.b(), self.again());
        let exists = vcs
            .branch_exists(&self.branch)
            .map_err(|e| before.tool(e))?;
        let (from, start) = if exists {
            (None, self.branch.as_str())
        } else {
            (Some(self.base), self.base)
        };
        let shown = clean(start);
        let file = clean(path);
        let next = format!("commit {file} on {shown}, then run {again} again");
        let changed = vcs.changed_paths().map_err(|e| before.tool(e))?;
        if changed.iter().any(|changed| changed == path) {
            return Err(Refusal::new(
                "shipmaster",
                &format!(
                    "item file {file} has changes in {}",
                    clean(&root.display().to_string())
                ),
                &format!(
                    "shipmaster makes the item's worktree from {shown}'s commit, so the sessions would read the committed item file, not these changes"
                ),
                &next,
            ));
        }
        if !trees.holds(start, path).map_err(|e| before.tool(e))? {
            return Err(Refusal::new(
                "shipmaster",
                &format!("item file {file} is not committed on {shown}"),
                &format!(
                    "shipmaster makes the item's worktree from {shown}, and the sessions read the item file there"
                ),
                &next,
            ));
        }
        trees.add(&self.at, &self.branch, from).map_err(|error| {
            let timed_out = error.timed_out();
            match error {
                // Item 078: a deadline usually leaves the worktree made, as a failed hook.
                ToolError::Failed { what, detail }
                | ToolError::TimedOut { what, detail }
                | ToolError::Cancelled { what, detail } => crate::deadline_coded(
                    timed_out,
                    Refusal::new(
                        "shipmaster",
                        &format!("{} failed", clean(&what)),
                        &clean(&detail),
                        &self.made(&clean(&what), from.is_some()),
                    ),
                ),
                other => before.tool(other),
            }
        })?;
        progress(&RunEvent::WorktreeCreated {
            worktree: w,
            branch: b,
            base: from.map(clean),
        });
        let start = trees.list().ok().and_then(|records| {
            records
                .iter()
                .find(|record| self.on_branch(record))
                .and_then(WorktreeEntry::head)
        });
        Ok(Added {
            fresh: from.is_some(),
            start,
        })
    }

    /// Whether `record` is `W` with the item's branch.
    fn on_branch(&self, record: &WorktreeEntry) -> bool {
        record.branch() == Some(self.branch.as_str()) && self.is_w(record.path())
    }

    /// Whether the list's record of `W` has the item's branch at `head`.
    fn at_head(&self, records: &[WorktreeEntry], head: Sha) -> bool {
        records
            .iter()
            .any(|record| self.on_branch(record) && record.head() == Some(head))
    }

    /// `W`'s run lock: `Ok(None)` when this run took it, the holder when another run has it,
    /// and the reason when a port failed.
    fn lock(&self) -> Result<Option<RunHolder>, String> {
        let git_dir = self
            .ports
            .trees
            .worktree_git_dir(&self.at)
            .map_err(reason)?;
        let now = self.ports.wall.now();
        self.ports
            .lock
            .acquire(&git_dir, self.id, now)
            .map_err(reason)
    }

    /// The line for a run lock another run holds.
    fn held(&self, holder: &RunHolder) -> String {
        format!(
            "shipmaster: worktree {} kept: another shipmaster run holds it ({})",
            self.w(),
            clean(holder.path())
        )
    }

    /// Step 7: removes `W` after the merge when nothing would be lost; the line that says so.
    fn after_merge(&self, head: Sha) -> RunEvent {
        let (w, b) = (self.w(), self.b());
        match self.lock() {
            Err(reason) => self.left(false, format!("shipmaster: worktree {w} kept: {reason}")),
            Ok(Some(holder)) => self.left(false, self.held(&holder)),
            Ok(None) => {
                let (removed, line) = match self.ports.trees.list() {
                    Err(error) => (
                        false,
                        format!("shipmaster: worktree {w} kept: {}", reason(error)),
                    ),
                    Ok(records) if !self.at_head(&records, head) => (
                        false,
                        format!(
                            "shipmaster: worktree {w} kept: it is not on {b} at the merged head {}",
                            head.as_str()
                        ),
                    ),
                    Ok(_) => match self.ports.trees.remove(&self.at) {
                        Ok(()) => (true, format!("shipmaster: worktree {w} removed; {b} stays")),
                        Err(error) => (
                            false,
                            format!("shipmaster: worktree {w} kept: {}", reason(error)),
                        ),
                    },
                };
                self.ports.lock.release();
                self.left(removed, line)
            }
        }
    }

    /// Item 079: the line after the run in `W`, and whether `W` was removed.
    fn left(&self, removed: bool, line: String) -> RunEvent {
        RunEvent::WorktreeLeft {
            worktree: self.w(),
            removed,
            line,
        }
    }

    /// Step 8: removes `W` (and the branch, when this run made it) when this run made `W` and
    /// left no commit there; else the kept line `K`.
    fn after_refusal(&self, added: Option<Added>) -> RunEvent {
        match self.lock() {
            Err(_) => self.left(false, self.kept()),
            Ok(Some(holder)) => self.left(false, self.held(&holder)),
            Ok(None) => {
                let removed = match added {
                    Some(Added {
                        fresh,
                        start: Some(start),
                    }) => {
                        let clean_at_start = self
                            .ports
                            .trees
                            .list()
                            .is_ok_and(|records| self.at_head(&records, start));
                        (clean_at_start && self.ports.trees.remove(&self.at).is_ok())
                            .then_some((fresh, start))
                    }
                    _ => None,
                };
                self.ports.lock.release();
                match removed {
                    None => self.left(false, self.kept()),
                    Some((true, start)) => self.left(true, self.delete_branch(start)),
                    Some((false, _)) => self.left(
                        true,
                        format!(
                            "shipmaster: worktree {} removed: the run left no commit there; {} stays",
                            self.w(),
                            self.b()
                        ),
                    ),
                }
            }
        }
    }

    /// Deletes the branch this run made, at the commit it started at; the line that says so.
    fn delete_branch(&self, start: Sha) -> String {
        let (w, b) = (self.w(), self.b());
        match self.ports.trees.delete_branch(&self.branch, &start) {
            Ok(()) => format!(
                "shipmaster: worktree {w} removed and {b} deleted: the run left no commit there; follow the refusal's Next on {}, not on {b}, then run {}",
                clean(self.base),
                self.again()
            ),
            Err(error) => format!(
                "shipmaster: worktree {w} removed; {b} kept: {}",
                reason(error)
            ),
        }
    }

    /// Choice 10's kept line `K`.
    fn kept(&self) -> String {
        let (w, b) = (self.w(), self.b());
        format!(
            "shipmaster: worktree {w} kept for {b}; run the Next line's commands in {w} (git switch {} fails there), then go on with {}; to start over, once no shipmaster run or session uses it: git worktree remove {w} && git branch -D {b} (this drops every commit on {b})",
            clean(self.base),
            self.again()
        )
    }

    /// Item 059: the Next line of a failed `git worktree add`, from what git made before it
    /// failed: (H) when a record holds the branch, (M) when only a new branch exists, else
    /// today's line. A locked or prunable record, or a read that fails, keeps today's line.
    fn made(&self, what: &str, fresh: bool) -> String {
        let (w, b, again) = (self.w(), self.b(), self.again());
        let today = format!(
            "fix what {what} reported (move or delete {w} if nothing in it is yours), then run {again} again"
        );
        let Ok(records) = self.ports.trees.list() else {
            return today;
        };
        let record = records
            .iter()
            .find(|record| record.branch() == Some(self.branch.as_str()));
        match record {
            Some(record) if record.locked().is_some() || record.prunable() => today,
            Some(_) => {
                let undo = if fresh {
                    format!(
                        "git worktree remove {w} && git branch -D {b} (this drops every commit on {b})"
                    )
                } else {
                    format!("git worktree remove {w} ({b} and its commits stay)")
                };
                format!(
                    "git made the worktree {w} for {b} before it failed; fix what {what} reported, then run {again} again to go on in {w}, or, to undo it: {undo}"
                )
            }
            None if fresh && matches!(self.ports.vcs.branch_exists(&self.branch), Ok(true)) => {
                format!(
                    "git made the branch {b} before it failed, and no worktree; fix what {what} reported (move or delete {w} if nothing in it is yours), then run {again} again, which adds {w} for {b}, or, to undo it: git branch -D {b} (this drops every commit on {b})"
                )
            }
            None => today,
        }
    }
}

/// A port error after the add, as the kept lines name it.
fn reason(error: ToolError) -> String {
    clean(&match error {
        ToolError::Failed { what, detail }
        | ToolError::TimedOut { what, detail }
        | ToolError::Cancelled { what, detail } => {
            format!("{what} failed: {detail}")
        }
        ToolError::Missing { program } => format!("{program} is not installed or not on PATH"),
        ToolError::Refused(refusal) => refusal.what().to_owned(),
    })
}
