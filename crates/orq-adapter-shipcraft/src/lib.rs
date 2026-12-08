//! Adapter: reads a project's Shipcraft state, `.shipcraft.toml [roles]` and the
//! text of `shipcraft status`, behind the core's `ShipcraftRead` port (ADR-003).

use orq_core::{ProjectStatus, Refusal, Role, Roles, ShipcraftRead, ToolError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

const CONFIG: &str = ".shipcraft.toml";
const STATUS: &str = "shipcraft status";

pub struct ShipcraftCli {
    project: PathBuf,
    program: PathBuf,
    temp_dir: Option<PathBuf>,
    marker: Option<(String, String)>,
}
impl ShipcraftCli {
    /// Item 036: `shipcraft pr` runs with `<name>=<value>` in its environment, replacing an
    /// inherited value; an empty value gives `1`. `status` and `red` do not get it. A later
    /// call replaces an earlier one.
    pub fn with_session_marker(self, name: &str, value: &str) -> ShipcraftCli {
        let value = if value.is_empty() { "1" } else { value };
        Self {
            marker: Some((name.to_owned(), value.to_owned())),
            ..self
        }
    }

    /// Runs `shipcraft` from PATH; a missing one is `Missing { program: "shipcraft" }`.
    pub fn new(project: &Path) -> ShipcraftCli {
        Self::with_program(project, Path::new("shipcraft"))
    }
    /// Runs that program; a missing one is `Missing { program: <that path> }`.
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli {
        Self {
            project: project.to_owned(),
            program: program.to_owned(),
            temp_dir: None,
            marker: None,
        }
    }
    /// The body's folder goes under `dir` instead of `std::env::temp_dir()`.
    /// The same rules apply: made absolute, canonicalized, refused inside the project.
    pub fn with_temp_dir(self, dir: &Path) -> ShipcraftCli {
        Self {
            temp_dir: Some(dir.to_owned()),
            ..self
        }
    }
}

fn config_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: CONFIG.into(),
        detail: detail.into(),
    }
}

fn status_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: STATUS.into(),
        detail: detail.into(),
    }
}

fn role(name: &str, value: &toml::Value) -> Result<Role, ToolError> {
    let text = |key: &str, value: Option<&toml::Value>| match value {
        None => Ok(None),
        Some(toml::Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(config_failed(format!(
            "[roles] {name}.{key} must be a string"
        ))),
    };
    match value {
        toml::Value::String(agent) => Ok(Role {
            agent: agent.clone(),
            model: None,
            effort: None,
        }),
        toml::Value::Table(table) => Ok(Role {
            agent: text("agent", table.get("agent"))?.ok_or_else(|| {
                config_failed(format!("[roles] {name} is a table without `agent`"))
            })?,
            model: text("model", table.get("model"))?,
            effort: text("effort", table.get("effort"))?,
        }),
        _ => Err(config_failed(format!(
            "[roles] {name} must be a string or a table with `agent`"
        ))),
    }
}

fn parse_roles(text: &str) -> Result<Roles, ToolError> {
    let doc: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| config_failed(e.to_string().trim_end().to_owned()))?;
    let Some(roles) = doc.get("roles") else {
        return Ok(Roles::default());
    };
    let toml::Value::Table(roles) = roles else {
        return Err(config_failed("[roles] must be a table"));
    };
    let get = |name: &str| roles.get(name).map(|value| role(name, value)).transpose();
    Ok(Roles {
        red: get("red")?,
        green: get("green")?,
        review: get("review")?,
    })
}

fn parse_status(stdout: &str) -> Result<ProjectStatus, ToolError> {
    let mut branch = None;
    let mut locks = None;
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("shipcraft: branch ") {
            branch.get_or_insert(rest.trim());
        } else if let Some(rest) = line.strip_prefix("shipcraft: open locks: ") {
            locks.get_or_insert(rest.trim());
        }
    }
    let branch = branch.ok_or_else(|| status_failed("no `shipcraft: branch` line on stdout"))?;
    let locks = locks.ok_or_else(|| status_failed("no `shipcraft: open locks:` line on stdout"))?;
    let paths: Vec<&str> = if locks == "none" {
        Vec::new()
    } else {
        locks.split(", ").map(str::trim).collect()
    };
    Ok(ProjectStatus::new(branch, &paths))
}

/// The refusal on stderr, from its `<by> refused:` line to the end.
fn refusal(stderr: &str) -> Option<Refusal> {
    let mut start = 0;
    for line in stderr.split_inclusive('\n') {
        if line.starts_with("shipcraft refused: ") {
            return Refusal::verbatim(&stderr[start..]);
        }
        start += line.len();
    }
    None
}

impl ShipcraftRead for ShipcraftCli {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        let path = self.project.join(CONFIG);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(config_failed(format!(
                    "cannot read {}: {e}",
                    path.display()
                )));
            }
        };
        parse_roles(&text).map(Some)
    }

    fn status(&self) -> Result<ProjectStatus, ToolError> {
        if !self.project.is_dir() {
            return Err(status_failed(format!(
                "{} is not a directory",
                self.project.display()
            )));
        }
        let output = match Command::new(&self.program)
            .arg("status")
            .current_dir(&self.project)
            .output()
        {
            Ok(output) => output,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(ToolError::Missing {
                    program: self.program.to_string_lossy().into_owned(),
                });
            }
            Err(e) => {
                return Err(status_failed(format!(
                    "cannot run {}: {e}",
                    self.program.display()
                )));
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match output.status.code() {
            Some(0) => parse_status(&stdout),
            Some(1) => match refusal(&stderr) {
                Some(refusal) => Err(ToolError::Refused(refusal)),
                None => Err(status_failed(format!(
                    "exited with 1 without a refusal; stderr: {}",
                    stderr.trim_end()
                ))),
            },
            Some(code) => Err(status_failed(format!(
                "exited with {code}; stderr: {}",
                stderr.trim_end()
            ))),
            None => Err(status_failed(format!(
                "ended by a signal; stderr: {}",
                stderr.trim_end()
            ))),
        }
    }
}

impl orq_core::ShipcraftBriefs for ShipcraftCli {
    fn brief(&self, phase: orq_core::Phase) -> Result<Option<String>, ToolError> {
        let name = format!(".shipcraft/briefs/{}.md", phase.name());
        match std::fs::read_to_string(self.project.join(&name)) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(ToolError::Failed {
                what: name,
                detail: e.to_string(),
            }),
        }
    }
}

const RED: &str = "shipcraft red";

fn failed(what: &str, detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}

/// The lock path of stdout's `RED locked at <path>: …` line.
fn locked_path(stdout: &str) -> Option<&str> {
    stdout.lines().find_map(|line| {
        let (_, rest) = line.split_once("RED locked at ")?;
        let path = rest.split_once(": ")?.0.trim();
        (!path.is_empty()).then_some(path)
    })
}

impl ShipcraftCli {
    /// `shipcraft red` with `args`, stdin closed, no session marker; its errors name `what`.
    fn run_red(&self, args: &[String], what: &str) -> Result<String, ToolError> {
        if !self.project.is_dir() {
            return Err(failed(
                what,
                format!("{} is not a directory", self.project.display()),
            ));
        }
        let output = match Command::new(&self.program)
            .arg("red")
            .args(args)
            .current_dir(&self.project)
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(output) => output,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(ToolError::Missing {
                    program: self.program.to_string_lossy().into_owned(),
                });
            }
            Err(e) => {
                return Err(failed(
                    what,
                    format!("cannot run {}: {e}", self.program.display()),
                ));
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match output.status.code() {
            Some(0) => locked_path(&stdout).map(str::to_owned).ok_or_else(|| {
                failed(
                    what,
                    format!(
                        "exited with 0 without a `RED locked at` line; stdout: {}",
                        stdout.trim_end()
                    ),
                )
            }),
            Some(1) => match refusal(&stderr) {
                Some(refusal) => Err(ToolError::Refused(refusal)),
                None => Err(failed(
                    what,
                    format!(
                        "exited with 1 without a refusal; stderr: {}",
                        stderr.trim_end()
                    ),
                )),
            },
            Some(code) => Err(failed(
                what,
                format!("exited with {code}; stderr: {}", stderr.trim_end()),
            )),
            None => Err(failed(
                what,
                format!("ended by a signal; stderr: {}", stderr.trim_end()),
            )),
        }
    }
}

impl orq_core::ShipcraftRed for ShipcraftCli {
    fn red(&self) -> Result<String, ToolError> {
        self.run_red(&[], RED)
    }
    /// Item 040: `shipcraft red` with `fix.red_args()`, each its own argument.
    fn red_fix(&self, fix: &orq_core::ShippedFix) -> Result<String, ToolError> {
        self.run_red(&fix.red_args(), "shipcraft red --fix")
    }
}

const PR: &str = "shipcraft pr";

fn pr_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: PR.into(),
        detail: detail.into(),
    }
}

/// How a failed `shipcraft pr` ended: `exit <code>` or `ended by a signal`, then the last
/// line of stderr that is not blank (stdout's when stderr has none), as `orq-adapter-git`
/// says it.
fn ended(output: &std::process::Output) -> String {
    let how = match output.status.code() {
        Some(code) => format!("exit {code}"),
        None => "ended by a signal".to_owned(),
    };
    let last = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
    };
    match last(&output.stderr).or_else(|| last(&output.stdout)) {
        Some(line) => format!("{how}: {line}"),
        None => how,
    }
}

/// A new folder of its own under `base`, which must lie outside `project`. The base is
/// made absolute against orq's current directory, then canonicalized, so the folder
/// returned is absolute and names the same place from the project's directory.
fn body_folder(base: &Path, project: &Path) -> Result<PathBuf, ToolError> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let cannot = |e: &dyn std::fmt::Display| {
        pr_failed(format!(
            "cannot create a folder for the PR body under {}: {e}",
            base.display()
        ))
    };
    let base = std::path::absolute(base)
        .and_then(std::fs::canonicalize)
        .map_err(|e| cannot(&e))?;
    let project = std::fs::canonicalize(project).map_err(|e| {
        pr_failed(format!(
            "cannot resolve the project {}: {e}",
            project.display()
        ))
    })?;
    if base.starts_with(&project) {
        return Err(pr_failed(format!(
            "the temporary folder {} is inside the project {}; set TMPDIR to a folder outside it",
            base.display(),
            project.display()
        )));
    }
    let pid = std::process::id();
    let mut last = None;
    for _ in 0..100 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = base.join(format!("orq-pr-body-{pid}-{n}-{nanos}"));
        match std::fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => last = Some(e),
            Err(e) => return Err(cannot(&e)),
        }
    }
    Err(cannot(&last.map_or_else(String::new, |e| e.to_string())))
}

impl ShipcraftCli {
    /// Runs `shipcraft pr` with the body at `body`, and reads how it ended.
    fn run_pr(&self, title: &str, body: &Path) -> Result<(), ToolError> {
        let mut command = Command::new(&self.program);
        command
            .arg("pr")
            .arg("--title")
            .arg(title)
            .arg("--body")
            .arg(body)
            .current_dir(&self.project)
            .stdin(std::process::Stdio::null());
        if let Some((name, value)) = &self.marker {
            command.env(name, value);
        }
        let output = match command.output() {
            Ok(output) => output,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(ToolError::Missing {
                    program: self.program.to_string_lossy().into_owned(),
                });
            }
            Err(e) => {
                return Err(pr_failed(format!(
                    "cannot run {}: {e}",
                    self.program.display()
                )));
            }
        };
        if output.status.success() {
            return Ok(());
        }
        if output.status.code() == Some(1) {
            // The stream was not measured (item 009 fact 7): stderr first, then stdout.
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(refusal) = refusal(&stderr).or_else(|| refusal(&stdout)) {
                return Err(ToolError::Refused(refusal));
            }
        }
        Err(pr_failed(ended(&output)))
    }
}

impl orq_core::ShipcraftPr for ShipcraftCli {
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError> {
        if !self.project.is_dir() {
            return Err(pr_failed(format!(
                "{} is not a directory",
                self.project.display()
            )));
        }
        let base = match &self.temp_dir {
            Some(dir) => dir.clone(),
            None => std::env::temp_dir(),
        };
        let folder = body_folder(&base, &self.project)?;
        let file = folder.join("pr-body.md");
        let result = match std::fs::write(&file, body) {
            Ok(()) => self.run_pr(title, &file),
            Err(e) => Err(pr_failed(format!(
                "cannot write the PR body {}: {e}",
                file.display()
            ))),
        };
        // `shipcraft pr` has ended: nothing reads the body any more.
        let _ = std::fs::remove_dir_all(&folder);
        result
    }
}

/// Item 015: what a fix round reads of Shipcraft. `ci_record` reads Shipcraft's private run
/// record and its CI log's time; `protected` reads `.shipcraft.toml` (item 015 choices 5 and 8,
/// this item's reading of ADR-003).
const RUNS: &str = "shipcraft runs";
const FIX_CONFIG: &str = "shipcraft config";

fn fix_config_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: FIX_CONFIG.into(),
        detail: detail.into(),
    }
}

/// The glob characters orq does not read (item 015 choice 8).
const UNREAD: [char; 5] = ['?', '[', ']', '{', '}'];

/// One path segment against one glob segment: `*` matches any run of characters (dot files
/// included); every other character matches itself.
fn segment_matches(glob: &[u8], text: &[u8]) -> bool {
    match glob.split_first() {
        None => text.is_empty(),
        Some((b'*', rest)) => (0..=text.len()).any(|skip| segment_matches(rest, &text[skip..])),
        Some((byte, rest)) => text
            .split_first()
            .is_some_and(|(first, tail)| first == byte && segment_matches(rest, tail)),
    }
}

/// A path against a glob, both split on `/`: `**` matches zero or more segments.
fn glob_matches(glob: &[&str], path: &[&str]) -> bool {
    match glob.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| glob_matches(rest, &path[skip..])),
        Some((segment, rest)) => path.split_first().is_some_and(|(first, tail)| {
            segment_matches(segment.as_bytes(), first.as_bytes()) && glob_matches(rest, tail)
        }),
    }
}

/// `test_command` or `check` as tokens; missing is none, and `{junit}` is no token.
fn tokens(doc: &toml::Table, key: &str) -> Result<Vec<String>, ToolError> {
    match doc.get(key) {
        None => Ok(vec![]),
        Some(toml::Value::String(text)) => Ok(text
            .split_whitespace()
            .filter(|token| *token != "{junit}")
            .map(|token| {
                // Item 016 choice 3: Shipcraft runs `./x.sh` as the file `x.sh`.
                let mut token = token;
                while let Some(rest) = token.strip_prefix("./") {
                    token = rest;
                }
                token
            })
            .filter(|token| !token.is_empty())
            .map(str::to_owned)
            .collect()),
        Some(_) => Err(fix_config_failed(format!("{key} is not a string"))),
    }
}

impl orq_core::ShipcraftFix for ShipcraftCli {
    fn ci_record(
        &self,
        git_dir: &Path,
        common_dir: &Path,
        branch: &str,
        head: &orq_core::Sha,
    ) -> Result<Option<orq_core::CiRecord>, ToolError> {
        use serde_json::Value;
        let path = common_dir.join("shipcraft").join("runs.jsonl");
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(ToolError::Failed {
                    what: RUNS.into(),
                    detail: format!("cannot read {}: {e}", path.display()),
                });
            }
        };
        // The last CI row of the branch: every worktree appends to the same file.
        let row = bytes
            .split(|byte| *byte == b'\n')
            .filter_map(|line| match serde_json::from_slice::<Value>(line) {
                Ok(Value::Object(row)) => Some(row),
                _ => None,
            })
            .rfind(|row| {
                row.get("layer").and_then(Value::as_str) == Some("ci")
                    && row.get("branch").and_then(Value::as_str) == Some(branch)
            });
        let Some(row) = row else {
            return Ok(None);
        };
        let at_head = row
            .get("commit")
            .and_then(Value::as_str)
            .and_then(orq_core::Sha::parse)
            .is_some_and(|commit| commit == *head);
        let failed_run = row
            .get("result")
            .and_then(Value::as_str)
            .is_some_and(|result| result != "passed");
        let Some(at) = row.get("at").and_then(Value::as_f64) else {
            return Ok(None);
        };
        if !at_head || !failed_run {
            return Ok(None);
        }
        // The log ties to the row only when it is not newer than the row (choice 5).
        let log = git_dir.join("shipcraft").join("output").join("ci.log");
        let written = std::fs::metadata(&log)
            .ok()
            .filter(std::fs::Metadata::is_file)
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok());
        let Some(written) = written else {
            return Ok(None);
        };
        if written.as_secs() as f64 > at + 2.0 {
            return Ok(None);
        }
        let text = |key: &str| row.get(key).and_then(Value::as_str).unwrap_or_default();
        let failed: Vec<&str> = match row.get("failed") {
            Some(Value::Array(cases)) => cases.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        Ok(Some(orq_core::CiRecord::new(
            text("code"),
            text("reason"),
            &failed,
            &log.display().to_string(),
        )))
    }

    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError> {
        let path = self.project.join(CONFIG);
        let text = std::fs::read_to_string(&path)
            .map_err(|e| fix_config_failed(format!("cannot read {}: {e}", path.display())))?;
        let doc: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| fix_config_failed(e.to_string().trim_end().to_owned()))?;
        let globs = match doc.get("test_globs") {
            None => return Err(fix_config_failed("no test_globs")),
            Some(toml::Value::Array(globs)) if globs.is_empty() => {
                return Err(fix_config_failed("test_globs is empty"));
            }
            Some(toml::Value::Array(globs)) => globs
                .iter()
                .map(|glob| {
                    glob.as_str().ok_or_else(|| {
                        fix_config_failed("test_globs holds a value that is not a string")
                    })
                })
                .collect::<Result<Vec<&str>, ToolError>>()?,
            Some(_) => return Err(fix_config_failed("test_globs is not an array of strings")),
        };
        for glob in &globs {
            if glob.contains(UNREAD) {
                return Err(fix_config_failed(format!(
                    "test glob {glob} uses a pattern orq does not read"
                )));
            }
        }
        let mut named = tokens(&doc, "test_command")?;
        named.extend(tokens(&doc, "check")?);
        let globs: Vec<Vec<&str>> = globs.iter().map(|glob| glob.split('/').collect()).collect();
        Ok(paths
            .iter()
            .filter(|path| {
                let parts: Vec<&str> = path.split('/').collect();
                named.iter().any(|token| token == *path)
                    || globs.iter().any(|glob| glob_matches(glob, &parts))
            })
            .cloned()
            .collect())
    }
}

const REDO: &str = "shipcraft red --redo";

fn redo_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: REDO.into(),
        detail: detail.into(),
    }
}

/// The lock path of a `RED redone at <path>: …` line.
fn redone_path(stdout: &str) -> Option<&str> {
    stdout.lines().find_map(|line| {
        let (_, rest) = line.split_once("RED redone at ")?;
        let path = rest.split_once(": ")?.0.trim();
        (!path.is_empty()).then_some(path)
    })
}

/// Item 037: `shipcraft red --redo` in the project, stdin closed, no session marker, its
/// exits worded as `red()` words them.
impl orq_core::ShipcraftRedo for ShipcraftCli {
    fn redo(&self) -> Result<Option<String>, ToolError> {
        if !self.project.is_dir() {
            return Err(redo_failed(format!(
                "{} is not a directory",
                self.project.display()
            )));
        }
        let output = match Command::new(&self.program)
            .args(["red", "--redo"])
            .current_dir(&self.project)
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(output) => output,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(ToolError::Missing {
                    program: self.program.to_string_lossy().into_owned(),
                });
            }
            Err(e) => {
                return Err(redo_failed(format!(
                    "cannot run {}: {e}",
                    self.program.display()
                )));
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match output.status.code() {
            Some(0) => {
                if let Some(path) = redone_path(&stdout) {
                    Ok(Some(path.to_owned()))
                } else if stdout.lines().any(|line| line.contains("RED unchanged: ")) {
                    Ok(None)
                } else {
                    Err(redo_failed(format!(
                        "exited with 0 without a RED redone or RED unchanged line; stdout: {}",
                        stdout.trim()
                    )))
                }
            }
            Some(1) => match refusal(&stderr) {
                Some(refusal) => Err(ToolError::Refused(refusal)),
                None => Err(redo_failed(format!(
                    "exited with 1 without a refusal; stderr: {}",
                    stderr.trim()
                ))),
            },
            Some(code) => Err(redo_failed(format!(
                "exited with {code}; stderr: {}",
                stderr.trim_end()
            ))),
            None => Err(redo_failed(format!(
                "ended by a signal; stderr: {}",
                stderr.trim_end()
            ))),
        }
    }
}

impl orq_core::ShipcraftReport for ShipcraftCli {
    fn delivery(&self) -> Result<Option<orq_core::DeliveryRead>, ToolError> {
        Err(ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
}
