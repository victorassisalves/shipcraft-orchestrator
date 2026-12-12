//! `orq pending <file> [--json]` (item 053): what in a queue file waits for a person, with
//! the evidence a decision needs. It reads what `orq status` reads, writes nothing and never
//! fetches.

use orq_adapter_git::GitCli;
use orq_adapter_item_files::{ItemFiles, QueueFile};
use orq_core::{
    ItemSource, PENDING_SCHEMA, PENDING_VERSION, PendingAnswer, PendingChoice, PendingEntry,
    PendingEvidence, PendingView, Phase, QueueSource, Timestamp, ToolError, VcsDirs, pending_view,
};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::UNIX_EPOCH;

const PENDING_USAGE: &str = "orq: usage: orq pending <file> [--json]";

/// A read error of an evidence file, which `pending_view` treats as no text.
fn read_failed(path: &Path, error: &std::io::Error) -> ToolError {
    ToolError::Failed {
        what: format!("reading {}", path.display()),
        detail: error.to_string(),
    }
}

/// The evidence adapter: metadata, `git rev-parse` and reads of regular files only; it
/// opens no file for writing.
pub(crate) struct EvidenceFiles;
impl PendingEvidence for EvidenceFiles {
    fn modified(&self, path: &Path) -> Option<Timestamp> {
        let meta = std::fs::metadata(path).ok().filter(|meta| meta.is_file())?;
        let since = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(Timestamp::from_unix_millis(
            u64::try_from(since.as_millis()).ok()?,
        ))
    }
    fn head_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError> {
        if !self.is_file(path) {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|file| file.take(limit).read_to_end(&mut bytes))
            .map_err(|error| read_failed(path, &error))?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }
    fn tail_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError> {
        if !self.is_file(path) {
            return Ok(None);
        }
        let read = || -> std::io::Result<Vec<u8>> {
            let mut file = File::open(path)?;
            let len = file.metadata()?.len();
            let mut bytes = Vec::new();
            if len <= limit {
                file.read_to_end(&mut bytes)?;
                return Ok(bytes);
            }
            // From the byte before the cut, so a cut at a line start keeps that line whole.
            file.seek(SeekFrom::Start(len - limit - 1))?;
            file.take(limit + 1).read_to_end(&mut bytes)?;
            let keep = bytes
                .iter()
                .position(|b| *b == b'\n')
                .map_or(bytes.len(), |at| at + 1);
            Ok(bytes.split_off(keep))
        };
        let bytes = read().map_err(|error| read_failed(path, &error))?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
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
    let json = args.iter().any(|arg| arg == "--json");
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--json" {
            continue;
        } else if arg.starts_with('-') {
            return usage(json);
        } else {
            positional.push(arg.as_str());
        }
    }
    let [file] = positional[..] else {
        return usage(json);
    };
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => return crate::refuse("pending", json, refused.refusal()),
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

pub(crate) fn usage(json: bool) -> ExitCode {
    crate::usage_error("pending", json, PENDING_USAGE)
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
        "pr": entry.pr().map_or(Value::Null, |(number, url)| json!({
            "number": number,
            "url": url,
        })),
        "refusal": entry.refusal(),
        "decisions": entry.decisions().iter().map(|decision| json!({
            "label": decision.label(),
            "text": decision.text(),
        })).collect::<Vec<_>>(),
        "answer": entry.answer().map_or(Value::Null, answer_json),
        "held": entry.held(),
        "answers": entry
            .answer_choices()
            .into_iter()
            .map(PendingChoice::name)
            .collect::<Vec<_>>(),
    })
}

/// The `answer` object of an entry, and of the `orq-answer` document (item 082).
pub(crate) fn answer_json(answer: &PendingAnswer) -> Value {
    json!({
        "id": answer.id(),
        "choice": answer.choice().name(),
        "at_row": answer.at_row().map(|at| at.to_string()),
        "at": answer.at().to_string(),
    })
}

fn view_json(view: &PendingView) -> Value {
    json!({
        "schema": PENDING_SCHEMA,
        "version": PENDING_VERSION,
        "file": view.file().display().to_string(),
        "count": view.entries().len(),
        "held": view.entries().iter().filter(|entry| entry.held()).count(),
        "entries": view.entries().iter().map(entry_json).collect::<Vec<_>>(),
    })
}
