//! `orq pending <file> [--json]` (item 053): what in a queue file waits for a person, with
//! the evidence a decision needs. It reads what `orq status` reads, writes nothing and never
//! fetches.

use orq_adapter_git::GitCli;
use orq_adapter_item_files::{ItemFiles, QueueFile};
use orq_core::{
    ItemSource, PENDING_SCHEMA, PENDING_VERSION, PendingEntry, PendingEvidence, PendingView, Phase,
    QueueSource, Timestamp, ToolError, VcsDirs, pending_view,
};
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PENDING_USAGE: &str = "orq: usage: orq pending <file> [--json]";

/// The evidence adapter: metadata and `git rev-parse` only; it opens no file for writing.
struct EvidenceFiles;
impl PendingEvidence for EvidenceFiles {
    fn modified(&self, _path: &Path) -> Option<Timestamp> {
        None
    }
    fn head_text(&self, _path: &Path, _limit: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _path: &Path, _limit: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn common_dir(&self, project: &Path) -> Result<PathBuf, ToolError> {
        GitCli::new(project).common_dir()
    }
    fn item_file(&self, project: &Path, item: &str) -> Option<PathBuf> {
        let spec = ItemFiles::new(project).load(item).ok()?;
        Some(project.join(spec.path()?))
    }
    fn is_file(&self, path: &Path) -> bool {
        std::fs::metadata(path).is_ok_and(|meta| meta.is_file())
    }
}

pub(crate) fn pending(args: &[String]) -> ExitCode {
    let mut json = false;
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--json" {
            json = true;
        } else if arg.starts_with('-') {
            return usage();
        } else {
            positional.push(arg.as_str());
        }
    }
    let [file] = positional[..] else {
        return usage();
    };
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => {
            crate::say(refused.refusal());
            return ExitCode::from(1);
        }
    };
    let view = crate::queue_view(&spec);
    let program = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .unwrap_or_else(|_| PathBuf::from("orq"));
    let pending = pending_view(&spec, &view, &EvidenceFiles, &program);
    let text = if json {
        serde_json::to_string_pretty(&view_json(&pending)).unwrap_or_default()
    } else {
        pending.to_string()
    };
    let mut stdout = std::io::stdout().lock();
    // A closed pipe (`orq pending | head`) is not an error of the view.
    let _ = writeln!(stdout, "{text}");
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

pub(crate) fn usage() -> ExitCode {
    crate::say(PENDING_USAGE);
    ExitCode::from(2)
}

fn path_json(path: Option<&Path>) -> Value {
    path.map_or(Value::Null, |path| json!(path.display().to_string()))
}

fn entry_json(entry: &PendingEntry) -> Value {
    json!({
        "id": entry.id(),
        "project": entry.project(),
        "item": entry.item(),
        "list": entry.list(),
        "reason": entry.reason(),
        "phase": entry.phase().map(Phase::name),
        "attempt": entry.attempt(),
        "why": entry.why(),
        "action": entry.action(),
        "next": entry.next(),
        "command": entry.command().map_or(Value::Null, |command| json!({
            "argv": command.argv(),
            "text": command.text(),
        })),
        "wrong_test": entry.wrong_test(),
        "branches": entry.branches(),
        "evidence": {
            "item_file": path_json(entry.item_file()),
            "journal": path_json(entry.journal()),
            "log": path_json(entry.log()),
            "worktree": path_json(entry.worktree()),
            "wrong_test_report": path_json(entry.wrong_test_report()),
        },
    })
}

fn view_json(view: &PendingView) -> Value {
    json!({
        "schema": PENDING_SCHEMA,
        "version": PENDING_VERSION,
        "file": view.file().display().to_string(),
        "count": view.entries().len(),
        "entries": view.entries().iter().map(entry_json).collect::<Vec<_>>(),
    })
}
