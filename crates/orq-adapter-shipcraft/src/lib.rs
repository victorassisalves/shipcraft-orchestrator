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
}
impl ShipcraftCli {
    /// Runs `shipcraft` from PATH; a missing one is `Missing { program: "shipcraft" }`.
    pub fn new(project: &Path) -> ShipcraftCli {
        Self::with_program(project, Path::new("shipcraft"))
    }
    /// Runs that program; a missing one is `Missing { program: <that path> }`.
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli {
        Self {
            project: project.to_owned(),
            program: program.to_owned(),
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

fn red_failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: RED.into(),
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

impl orq_core::ShipcraftRed for ShipcraftCli {
    fn red(&self) -> Result<String, ToolError> {
        if !self.project.is_dir() {
            return Err(red_failed(format!(
                "{} is not a directory",
                self.project.display()
            )));
        }
        let output = match Command::new(&self.program)
            .arg("red")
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
                return Err(red_failed(format!(
                    "cannot run {}: {e}",
                    self.program.display()
                )));
            }
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match output.status.code() {
            Some(0) => locked_path(&stdout).map(str::to_owned).ok_or_else(|| {
                red_failed(format!(
                    "exited with 0 without a `RED locked at` line; stdout: {}",
                    stdout.trim_end()
                ))
            }),
            Some(1) => match refusal(&stderr) {
                Some(refusal) => Err(ToolError::Refused(refusal)),
                None => Err(red_failed(format!(
                    "exited with 1 without a refusal; stderr: {}",
                    stderr.trim_end()
                ))),
            },
            Some(code) => Err(red_failed(format!(
                "exited with {code}; stderr: {}",
                stderr.trim_end()
            ))),
            None => Err(red_failed(format!(
                "ended by a signal; stderr: {}",
                stderr.trim_end()
            ))),
        }
    }
}

impl orq_core::ShipcraftPr for ShipcraftCli {
    fn pr(&self, _title: &str, _body: &str) -> Result<(), ToolError> {
        Err(ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
}
