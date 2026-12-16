//! Item 030: the queue lock of one queue file, an OS file lock on `<folder>/queue.lock`,
//! whose text names the holder's pid and since. The text is kept after a release; the next
//! take rewrites it whole.

use serde_json::{Value, json};
use shipmaster_core::{QueueLock, QueueLockGuard, QueueLockTake, Timestamp, ToolError};
use shipmaster_platform::OpenFlags;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

/// The holder line's schema version.
const VERSION: u64 = 1;
/// The longest holder text accepted; one more byte is read to tell a longer one.
const MAX_TEXT: u64 = 4096;

/// The pid and time named by a queue lock's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueHolder {
    pub pid: u32,
    pub since: Timestamp,
}

/// The queue lock `<folder>/queue.lock` (item 030).
pub struct QueueLockFile {
    folder: PathBuf,
}

impl QueueLockFile {
    /// Holds it; touches nothing. `folder`: `QueueSpec::folder()`, absolute.
    pub fn new(folder: &Path) -> QueueLockFile {
        Self {
            folder: folder.into(),
        }
    }

    /// RED stub for item 143.
    pub fn probe(&self) -> Result<bool, ToolError> {
        Ok(false)
    }

    /// RED stub for item 143.
    pub fn holder(&self) -> Option<QueueHolder> {
        None
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "queue lock".into(),
        detail,
    }
}

/// At most `MAX_TEXT + 1` bytes of `file` from its start; `None` on a read error.
fn read_text(file: &File) -> Option<Vec<u8>> {
    let mut text = Vec::new();
    // The descriptor's offset is 0: it was just opened and never read or written.
    file.take(MAX_TEXT + 1)
        .read_to_end(&mut text)
        .ok()
        .map(|_| text)
}

/// The pid and since a text names, when it is a line orq wrote.
fn holder(text: &[u8]) -> Option<(u32, Timestamp)> {
    if text.len() as u64 > MAX_TEXT {
        return None;
    }
    let (b'\n', body) = text.split_last()? else {
        return None;
    };
    if body.first() != Some(&b'{')
        || body.last() != Some(&b'}')
        || body.contains(&b'\n')
        || body.contains(&b'\r')
    {
        return None;
    }
    let body = std::str::from_utf8(body).ok()?;
    let Ok(Value::Object(object)) = serde_json::from_str::<Value>(body) else {
        return None;
    };
    if object.get("v").and_then(Value::as_u64) != Some(VERSION) {
        return None;
    }
    let pid = object
        .get("pid")
        .and_then(Value::as_u64)
        .filter(|pid| (2..=2_147_483_647).contains(pid))
        .and_then(|pid| u32::try_from(pid).ok())?;
    let since = object
        .get("since")
        .and_then(Value::as_str)
        .and_then(Timestamp::parse)?;
    Some((pid, since))
}

impl QueueLock for QueueLockFile {
    fn take(&self, since: Timestamp) -> Result<QueueLockTake, ToolError> {
        let folder = &self.folder;
        if !folder.is_absolute() {
            return Err(failed(format!(
                "queue lock folder {} is not absolute",
                folder.display()
            )));
        }
        match shipmaster_platform::create_private_dir(folder) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(failed(format!("cannot create {}: {e}", folder.display())));
            }
        }
        shipmaster_platform::links::real_root(folder).map_err(failed)?;
        match fs::metadata(folder) {
            Ok(meta) if meta.is_dir() => {}
            _ => return Err(failed(format!("{} is not a folder", folder.display()))),
        }
        let path = folder.join("queue.lock");
        let shown = path.display();
        let cannot_take = |e: std::io::Error| failed(format!("cannot take {shown}: {e}"));
        let not_regular = || failed(format!("cannot take {shown}: not a regular file"));
        match fs::symlink_metadata(&path) {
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
            &path,
            OpenFlags {
                private: true,
                ..crate::NO_FOLLOW
            },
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
            Err(TryLockError::WouldBlock) => {
                let found = read_text(&file).and_then(|t| holder(&t));
                return Ok(QueueLockTake::Held {
                    path,
                    pid: found.map(|(pid, _)| pid),
                    since: found.map(|(_, since)| since),
                });
            }
            Err(TryLockError::Error(e)) => return Err(cannot_take(e)),
        }
        let line = format!(
            "{}\n",
            json!({
                "v": VERSION,
                "pid": std::process::id(),
                "since": since.to_string(),
            })
        );
        let written = file
            .set_len(0)
            .and_then(|()| shipmaster_platform::write_all_at(&file, line.as_bytes(), 0));
        if let Err(e) = written {
            let _ = file.unlock();
            return Err(failed(format!("cannot write {shown}: {e}")));
        }
        let release = Box::new(move || {
            let _ = file.unlock();
            drop(file);
        });
        Ok(QueueLockTake::Taken(QueueLockGuard::new(&path, release)))
    }
}
