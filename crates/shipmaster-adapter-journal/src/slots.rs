//! Item 025: the session and runner slots of one queue file, as OS file locks on
//! `<folder>/{session,runner}-<k>.lock`, whose text names the holder's pid and session dir.

use serde_json::{Map, Value, json};
use shipmaster_core::{SessionProbe, SlotGuard, SlotKind, SlotState, Slots, ToolError};
use shipmaster_platform::GroupSignal;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The holder line's schema version (item 012 choice 2).
const VERSION: u64 = 1;
/// The longest holder text read; a holder line is far shorter.
const MAX_TEXT: u64 = 4096;
/// The detail for a text that is not a holder line.
const NOT: &str = "not a slot holder shipmaster wrote; empty it once no shipmaster run holds it";

/// The slot files `<folder>/{session,runner}-<k>.lock` (item 025).
pub struct SlotFiles {
    folder: PathBuf,
    probe: Arc<dyn SessionProbe + Send + Sync>,
    /// Item 096: once set, `try_take` returns `Cancelled` and takes nothing.
    cancel: Option<shipmaster_platform::Cancel>,
}

impl SlotFiles {
    /// Item 096: once cancelled, `try_take` returns `Cancelled` and takes nothing.
    pub fn with_cancel(self, cancel: shipmaster_platform::Cancel) -> SlotFiles {
        SlotFiles {
            cancel: Some(cancel),
            ..self
        }
    }

    /// Holds both; touches nothing. `folder`: `QueueSpec::folder()`, absolute (item 024).
    pub fn new(folder: &Path, probe: Arc<dyn SessionProbe + Send + Sync>) -> Self {
        Self {
            folder: folder.into(),
            probe,
            cancel: None,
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
        let file = shipmaster_platform::open(
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false),
            path,
            crate::NO_FOLLOW,
        )
        .map_err(|e| {
            if shipmaster_platform::links::is_loop(&e) {
                not_regular()
            } else {
                cannot_take(e)
            }
        })?;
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
        // Item 042: every answer but "free" unlocks the file before it drops it, so a copy of
        // the open file in a child that another thread starts cannot keep the lock alive.
        let free = self.read_holder(&shown, &file);
        if let Ok(true) = free {
            return Ok(Some(file));
        }
        let _ = file.unlock();
        free.map(|_| None)
    }

    /// Reads the holder text of a slot file whose lock `judge` holds: `Ok(true)` when the
    /// slot is free, `Ok(false)` when it is taken, `Err(detail)` when it cannot be judged.
    fn read_holder(&self, shown: &impl std::fmt::Display, file: &File) -> Result<bool, String> {
        let mut text = Vec::new();
        file.take(MAX_TEXT + 1)
            .read_to_end(&mut text)
            .map_err(|e| format!("cannot read {shown}: {e}"))?;
        if text.is_empty() {
            return Ok(true);
        }
        // Item 025's rule for a take: a text whose last byte is not `\n` is not a holder line
        // orq wrote, whatever it parses to (item 035). The probe keeps item 028's reading.
        if text.last() != Some(&b'\n') {
            return Err(format!("cannot read {shown}: {NOT}"));
        }
        match self.left(shown, &text)? {
            Left::Free => Ok(true),
            Left::Group(..) | Left::Session(..) => Ok(false),
        }
    }

    /// The helper `judge` and `probe_slot` share (item 028 choice 9): what a non-empty holder
    /// text on a lock no one holds says. Its holder line, the own-pid rule, the `/bin/kill`
    /// status rule and the session probe; `Err(detail)` when it cannot be judged.
    fn left(&self, shown: &impl std::fmt::Display, text: &[u8]) -> Result<Left, String> {
        let (pid, session_dir) =
            holder_line(text).map_err(|why| format!("cannot read {shown}: {why}"))?;
        if pid != std::process::id() {
            let status = shipmaster_platform::signal_group(GroupSignal::Probe, pid)
                .map_err(|e| format!("cannot run /bin/kill: {e}"))?;
            match status.code() {
                None => return Err(format!("cannot run /bin/kill: {status}")),
                Some(0) => return Ok(Left::Group(pid, session_dir)),
                Some(_) => {}
            }
        }
        match self.probe.running(Path::new(&session_dir)) {
            Ok(Some(_)) => Ok(Left::Session(pid, session_dir)),
            Ok(None) => Ok(Left::Free),
            Err(ToolError::Failed { what, detail }) => Err(format!(
                "cannot probe the session of {shown}: {what}: {detail}"
            )),
            Err(e) => Err(format!("cannot probe the session of {shown}: {e:?}")),
        }
    }
}

/// What a holder text left on a free lock says.
enum Left {
    /// No process of it runs: the slot is free.
    Free,
    /// Its process group still runs: pid and session dir.
    Group(u32, String),
    /// Its session still runs: pid and session dir.
    Session(u32, String),
}

/// The pid and session dir of a holder line orq wrote, or why the text is not one.
fn holder_line(text: &[u8]) -> Result<(u32, String), String> {
    let not = || NOT.to_string();
    if text.len() as u64 > MAX_TEXT {
        return Err(not());
    }
    let Some((b'\n', body)) = text.split_last() else {
        return Err(newer(text).unwrap_or_else(not));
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
        Some(v) if v > VERSION => return Err(format!("written by a newer shipmaster (v {v})")),
        _ => return Err(not()),
    }
    fields(&object).ok_or_else(not)
}

/// "written by a newer orq (v <n>)" for a JSON object whose `v` is above [`VERSION`].
fn newer(text: &[u8]) -> Option<String> {
    let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(text) else {
        return None;
    };
    object
        .get("v")
        .and_then(Value::as_u64)
        .filter(|v| *v > VERSION)
        .map(|v| format!("written by a newer shipmaster (v {v})"))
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
        if self
            .cancel
            .as_ref()
            .is_some_and(shipmaster_platform::Cancel::is_cancelled)
        {
            return Err(ToolError::Cancelled {
                what: "slot".into(),
                detail: "cancelled".into(),
            });
        }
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
        match shipmaster_platform::create_private_dir(folder) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(failed(format!("cannot create {}: {e}", folder.display())));
            }
        }
        shipmaster_platform::links::real_root(folder).map_err(failed)?;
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
                .and_then(|()| shipmaster_platform::write_all_at(&file, line.as_bytes(), 0));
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

/// Item 028: a slot read without taking it. It opens the file read-only, creates nothing,
/// sends no signal, and tries a shared lock once, only on a non-empty text, dropping it at once.
impl shipmaster_core::SlotProbe for SlotFiles {
    fn probe_slot(&self, kind: SlotKind, index: u32) -> SlotState {
        let path = self.folder.join(format!("{}-{index}.lock", kind.name()));
        self.probe_path(&path).with_path(&path)
    }
}

impl SlotFiles {
    fn probe_path(&self, path: &Path) -> SlotState {
        let shown = path.display();
        let cannot_read =
            |e: std::io::Error| SlotState::unjudged(&format!("cannot read {shown}: {e}"));
        let not_regular =
            || SlotState::unjudged(&format!("cannot read {shown}: not a regular file"));
        match fs::symlink_metadata(path) {
            Ok(meta) if !meta.file_type().is_file() => return not_regular(),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => return SlotState::free(),
            Err(e) => return cannot_read(e),
        }
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return SlotState::free(),
            Err(e) => return cannot_read(e),
        };
        match file.metadata() {
            Ok(meta) if !meta.file_type().is_file() => return not_regular(),
            Ok(_) => {}
            Err(e) => return cannot_read(e),
        }
        let mut text = Vec::new();
        if let Err(e) = (&file).take(MAX_TEXT + 1).read_to_end(&mut text) {
            return cannot_read(e);
        }
        if text.is_empty() {
            return SlotState::free();
        }
        match file.try_lock_shared() {
            Ok(()) => {
                let _ = file.unlock();
            }
            Err(TryLockError::WouldBlock) => {
                return match holder_line(&text) {
                    Ok((pid, dir)) => SlotState::held(Some(pid)).with_session_dir(&dir),
                    Err(_) => SlotState::held(None),
                };
            }
            Err(TryLockError::Error(e)) => return cannot_read(e),
        }
        drop(file);
        match self.left(&shown, &text) {
            Ok(Left::Free) => SlotState::free(),
            Ok(Left::Group(pid, dir)) => SlotState::orphan_group(pid).with_session_dir(&dir),
            Ok(Left::Session(pid, dir)) => SlotState::orphan_session(pid).with_session_dir(&dir),
            Err(detail) => SlotState::unjudged(&detail),
        }
    }
}
