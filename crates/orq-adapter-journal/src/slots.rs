//! Item 025: the session and runner slots of one queue file, as OS file locks on
//! `<folder>/{session,runner}-<k>.lock`, whose text names the holder's pid and session dir.

use orq_core::{SessionProbe, SlotGuard, SlotKind, Slots, ToolError};
use serde_json::{Map, Value, json};
use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read};
use std::os::unix::fs::{DirBuilderExt, FileExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

/// The holder line's schema version (item 012 choice 2).
const VERSION: u64 = 1;
/// The longest holder text read; a holder line is far shorter.
const MAX_TEXT: u64 = 4096;
/// The detail for a text that is not a holder line.
const NOT: &str = "not a slot holder orq wrote; empty it once no orq run holds it";

/// The slot files `<folder>/{session,runner}-<k>.lock` (item 025).
pub struct SlotFiles {
    folder: PathBuf,
    probe: Arc<dyn SessionProbe + Send + Sync>,
}

impl SlotFiles {
    /// Holds both; touches nothing. `folder`: `QueueSpec::folder()`, absolute (item 024).
    pub fn new(folder: &Path, probe: Arc<dyn SessionProbe + Send + Sync>) -> Self {
        Self {
            folder: folder.into(),
            probe,
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Judges one slot: `Ok(Some(file))` when it is free (its lock held by `file`),
    /// `Ok(None)` when it is taken, `Err(detail)` when it cannot be judged.
    fn judge(&self, path: &Path) -> Result<Option<File>, String> {
        let shown = path.display();
        let cannot_take = |e: std::io::Error| format!("cannot take {shown}: {e}");
        let not_regular = || format!("cannot take {shown}: not a regular file");
        match fs::symlink_metadata(path) {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(cannot_take(e)),
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(cannot_take)?;
        match file.metadata() {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) => return Err(cannot_take(e)),
        }
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(e)) => return Err(cannot_take(e)),
        }
        // From here on, every return but the free one drops `file`, which closes it and
        // frees its lock without a write.
        let mut text = Vec::new();
        (&file)
            .take(MAX_TEXT + 1)
            .read_to_end(&mut text)
            .map_err(|e| format!("cannot read {shown}: {e}"))?;
        if text.is_empty() {
            return Ok(Some(file));
        }
        let (pid, session_dir) =
            holder_line(&text).map_err(|why| format!("cannot read {shown}: {why}"))?;
        if pid != std::process::id() {
            let status = Command::new("/bin/kill")
                .args(["-s", "0", "--", &format!("-{pid}")])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| format!("cannot run /bin/kill: {e}"))?;
            match status.code() {
                None => return Err(format!("cannot run /bin/kill: {status}")),
                Some(0) => return Ok(None),
                Some(_) => {}
            }
        }
        match self.probe.running(Path::new(&session_dir)) {
            Ok(Some(_)) => Ok(None),
            Ok(None) => Ok(Some(file)),
            Err(ToolError::Failed { what, detail }) => Err(format!(
                "cannot probe the session of {shown}: {what}: {detail}"
            )),
            Err(e) => Err(format!("cannot probe the session of {shown}: {e:?}")),
        }
    }
}

/// The pid and session dir of a holder line orq wrote, or why the text is not one.
fn holder_line(text: &[u8]) -> Result<(u32, String), String> {
    let not = || NOT.to_string();
    if text.len() as u64 > MAX_TEXT {
        return Err(not());
    }
    let Some((b'\n', body)) = text.split_last() else {
        return Err(not());
    };
    if body.first() != Some(&b'{')
        || body.last() != Some(&b'}')
        || body.contains(&b'\n')
        || body.contains(&b'\r')
    {
        return Err(not());
    }
    let body = std::str::from_utf8(body).map_err(|_| not())?;
    let Ok(Value::Object(object)) = serde_json::from_str::<Value>(body) else {
        return Err(not());
    };
    match object.get("v").and_then(Value::as_u64) {
        Some(VERSION) => {}
        Some(v) if v > VERSION => return Err(format!("written by a newer orq (v {v})")),
        _ => return Err(not()),
    }
    fields(&object).ok_or_else(not)
}

fn fields(object: &Map<String, Value>) -> Option<(u32, String)> {
    let pid = object
        .get("pid")
        .and_then(Value::as_u64)
        .filter(|pid| (2..=2_147_483_647).contains(pid))
        .and_then(|pid| u32::try_from(pid).ok())?;
    let dir = object
        .get("session_dir")
        .and_then(Value::as_str)
        .filter(|dir| dir.starts_with('/') && !dir.chars().any(char::is_control))?;
    Some((pid, dir.to_string()))
}

/// Empties the holder text, then unlocks and closes the file; errors are ignored.
fn release_file(file: File) {
    let _ = file.set_len(0);
    let _ = file.unlock();
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "slot".into(),
        detail,
    }
}

impl Slots for SlotFiles {
    fn try_take(
        &self,
        kind: SlotKind,
        limit: u32,
        session_dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError> {
        let folder = &self.folder;
        if !folder.is_absolute() {
            return Err(failed(format!(
                "slot folder {} is not absolute",
                folder.display()
            )));
        }
        let dir = session_dir
            .to_str()
            .filter(|dir| session_dir.is_absolute() && !dir.chars().any(char::is_control));
        let Some(dir) = dir else {
            let shown: String = session_dir
                .display()
                .to_string()
                .chars()
                .filter(|c| !c.is_control())
                .collect();
            return Err(failed(format!(
                "session dir {shown} is not an absolute UTF-8 path without control characters"
            )));
        };
        if limit == 0 {
            return Ok(None);
        }
        match DirBuilder::new().mode(0o700).create(folder) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(failed(format!("cannot create {}: {e}", folder.display())));
            }
        }
        let line = format!(
            "{}\n",
            json!({"v": VERSION, "pid": std::process::id(), "session_dir": dir})
        );
        let mut first_unjudged: Option<String> = None;
        for k in 1..=limit {
            let path = folder.join(format!("{}-{k}.lock", kind.name()));
            let file = match self.judge(&path) {
                Ok(Some(file)) => file,
                Ok(None) => continue,
                Err(detail) => {
                    first_unjudged.get_or_insert(detail);
                    continue;
                }
            };
            let written = file
                .set_len(0)
                .and_then(|()| file.write_all_at(line.as_bytes(), 0));
            if let Err(e) = written {
                release_file(file);
                first_unjudged.get_or_insert(format!("cannot write {}: {e}", path.display()));
                continue;
            }
            let release = Box::new(move || release_file(file));
            return Ok(Some(SlotGuard::new(kind, k, &path, release)));
        }
        match first_unjudged {
            Some(detail) => Err(failed(detail)),
            None => Ok(None),
        }
    }
}

impl orq_core::SlotProbe for SlotFiles {
    fn probe_slot(&self, _kind: SlotKind, _index: u32) -> orq_core::SlotState {
        orq_core::SlotState::unjudged("stub")
    }
}
