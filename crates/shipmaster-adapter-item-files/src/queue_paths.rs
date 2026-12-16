//! The person’s list of queue files (item 142): `<home>/.shipmaster/queues`, one absolute
//! path for each line, at most 64 KiB, private, written under an exclusive lock.
use shipmaster_core::ToolError;
use shipmaster_platform::OpenFlags;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The largest list, in bytes.
const MAX_BYTES: u64 = 65_536;
/// How many times `add` tries the lock, and how long it waits between tries.
const LOCK_TRIES: u32 = 20;
const LOCK_PAUSE: Duration = Duration::from_millis(50);

#[derive(Debug, Clone)]
pub struct QueuePaths {
    file: PathBuf,
}
impl QueuePaths {
    pub fn new(home: &Path) -> QueuePaths {
        Self {
            file: home.join(".shipmaster/queues"),
        }
    }
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Adds `queue`, as given, unless a line has it already; `true` when a line was added.
    pub fn add(&self, queue: &Path) -> Result<bool, ToolError> {
        let line = queue
            .to_str()
            .ok_or_else(|| failed("the path is not UTF-8".into()))?;
        if line.chars().any(char::is_control) {
            return Err(failed("the path holds a control character".into()));
        }
        // A known path takes no lock and writes nothing.
        if lines(&self.text()?).any(|known| known == line) {
            return Ok(false);
        }
        let folder = self.folder();
        if self.folder_exists()? == Folder::Missing {
            match shipmaster_platform::create_private_dir(folder) {
                Ok(()) => {}
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    self.folder_exists()?;
                }
                Err(e) => return Err(failed(format!("cannot create {}: {e}", show(folder)))),
            }
        }
        let list = show(&self.file);
        let mut handle = shipmaster_platform::open(
            OpenOptions::new().read(true).write(true).create(true),
            &self.file,
            OpenFlags {
                private: true,
                no_follow: true,
                non_blocking: true,
            },
        )
        .map_err(|e| failed(format!("cannot open {list}: {e}")))?;
        self.check_handle(&handle)?;
        lock(&handle, &list)?;
        let text = self.read_handle(&mut handle)?;
        if lines(&text).any(|known| known == line) {
            return Ok(false);
        }
        let mut added = String::new();
        if !text.is_empty() && !text.ends_with('\n') {
            added.push('\n');
        }
        added.push_str(line);
        added.push('\n');
        if (text.len() + added.len()) as u64 > MAX_BYTES {
            return Err(failed(format!("{list} is full, it holds at most 64 KiB")));
        }
        handle
            .seek(SeekFrom::End(0))
            .and_then(|_| handle.write_all(added.as_bytes()))
            .map_err(|e| failed(format!("cannot write {list}: {e}")))?;
        Ok(true)
    }

    /// The lines in order, repeats kept, empty ones skipped; none with no list.
    pub fn read(&self) -> Result<Vec<PathBuf>, ToolError> {
        Ok(lines(&self.text()?).map(PathBuf::from).collect())
    }

    fn folder(&self) -> &Path {
        self.file.parent().unwrap_or(Path::new("/"))
    }

    fn folder_exists(&self) -> Result<Folder, ToolError> {
        let folder = self.folder();
        match fs::symlink_metadata(folder) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Folder::Missing),
            Err(e) => Err(failed(format!("cannot read {}: {e}", show(folder)))),
            Ok(meta) if meta.file_type().is_symlink() => {
                Err(failed(format!("{} is a symlink", show(folder))))
            }
            Ok(meta) if !meta.is_dir() => Err(failed(format!("{} is not a folder", show(folder)))),
            Ok(_) => Ok(Folder::There),
        }
    }

    /// The list's text, checked; empty with no folder or no list. A path that is not a
    /// regular file is never opened.
    fn text(&self) -> Result<String, ToolError> {
        if self.folder_exists()? == Folder::Missing {
            return Ok(String::new());
        }
        let list = show(&self.file);
        match fs::symlink_metadata(&self.file) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(String::new()),
            Err(e) => return Err(failed(format!("cannot read {list}: {e}"))),
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(failed(format!("{list} is a symlink")));
            }
            Ok(meta) if !meta.is_file() => {
                return Err(failed(format!("{list} is not a regular file")));
            }
            Ok(_) => {}
        }
        let mut handle = shipmaster_platform::open(
            OpenOptions::new().read(true),
            &self.file,
            OpenFlags {
                private: false,
                no_follow: true,
                non_blocking: true,
            },
        )
        .map_err(|e| failed(format!("cannot open {list}: {e}")))?;
        self.check_handle(&handle)?;
        self.read_handle(&mut handle)
    }

    /// The open list is a regular file with one link.
    fn check_handle(&self, handle: &File) -> Result<(), ToolError> {
        let list = show(&self.file);
        let meta = handle
            .metadata()
            .map_err(|e| failed(format!("cannot read {list}: {e}")))?;
        if !meta.is_file() {
            return Err(failed(format!("{list} is not a regular file")));
        }
        let links = shipmaster_platform::link_count(&meta)
            .map_err(|e| failed(format!("cannot read {list}: {e}")))?;
        if links > 1 {
            return Err(failed(format!("{list} has {links} hard links")));
        }
        Ok(())
    }

    /// The whole text from the start: at most 64 KiB of UTF-8.
    fn read_handle(&self, handle: &mut File) -> Result<String, ToolError> {
        let list = show(&self.file);
        let cannot = |e: std::io::Error| failed(format!("cannot read {list}: {e}"));
        handle.seek(SeekFrom::Start(0)).map_err(cannot)?;
        let mut bytes = Vec::new();
        handle
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(cannot)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(failed(format!("{list} is larger than 64 KiB")));
        }
        String::from_utf8(bytes).map_err(|_| failed(format!("{list} is not UTF-8 text")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Folder {
    Missing,
    There,
}

/// The list's lines: split at each newline, one carriage return before it dropped, empty
/// lines skipped, nothing trimmed.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter(|line| !line.is_empty())
}

/// An exclusive lock, tried [`LOCK_TRIES`] times [`LOCK_PAUSE`] apart.
fn lock(handle: &File, list: &str) -> Result<(), ToolError> {
    for attempt in 0..LOCK_TRIES {
        match handle.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) => {
                if attempt + 1 < LOCK_TRIES {
                    std::thread::sleep(LOCK_PAUSE);
                }
            }
            Err(TryLockError::Error(e)) => {
                return Err(failed(format!("cannot lock {list}: {e}")));
            }
        }
    }
    Err(failed(format!("another process holds the lock of {list}")))
}

fn show(path: &Path) -> String {
    path.display().to_string()
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "queue list".into(),
        detail,
    }
}
