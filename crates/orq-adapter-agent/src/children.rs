//! Item 030: the queue's children, each `orq run` in its own process group with its output
//! appended to its log.
use orq_core::{ChildExit, ChildRequest, Children, ToolError};
use std::collections::HashMap;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};

/// The children `orq queue` started (item 030). It never signals, kills or waits on a child
/// in its `Drop`.
pub struct ChildProcesses {
    program: PathBuf,
    children: Mutex<HashMap<u32, (Child, File)>>,
}

impl ChildProcesses {
    /// Holds it; starts nothing. `program`: the orq program, absolute.
    pub fn new(program: &Path) -> ChildProcesses {
        Self {
            program: program.into(),
            children: Mutex::new(HashMap::new()),
        }
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    fn children(&self) -> MutexGuard<'_, HashMap<u32, (Child, File)>> {
        self.children
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "child".into(),
        detail,
    }
}

impl Children for ChildProcesses {
    fn spawn(&self, request: &ChildRequest) -> Result<u32, ToolError> {
        let log = request.log();
        // 1. The log folder.
        let logs = log.parent().unwrap_or(Path::new("/"));
        if let Some(queue) = logs.parent() {
            orq_platform::links::real_root(queue).map_err(failed)?;
        }
        match DirBuilder::new().mode(0o700).create(logs) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(failed(format!("cannot create {}: {e}", logs.display()))),
        }
        match fs::symlink_metadata(logs) {
            Ok(meta) if meta.is_dir() => {}
            _ => return Err(failed(format!("{} is not a folder", logs.display()))),
        }
        // 2. The log.
        let shown = log.display();
        let not_regular = || failed(format!("cannot open {shown}: not a regular file"));
        match fs::symlink_metadata(log) {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(failed(format!("cannot open {shown}: {e}"))),
        }
        let mut file: File = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(log)
            .map_err(|e| {
                if orq_platform::links::is_loop(&e) {
                    not_regular()
                } else {
                    failed(format!("cannot open {shown}: {e}"))
                }
            })?;
        match file.metadata() {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) => return Err(failed(format!("cannot open {shown}: {e}"))),
        }
        // 3. The start line.
        let args = request.args();
        let words: Vec<String> = args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        writeln!(
            file,
            "orq queue: starting {} {}",
            self.program.display(),
            words.join(" ")
        )
        .map_err(|e| failed(format!("cannot write {shown}: {e}")))?;
        // 4. The child.
        let start = file
            .try_clone()
            .and_then(|out| Ok((out, file.try_clone()?)))
            .and_then(|(out, err)| {
                Command::new(&self.program)
                    .args(&args)
                    .current_dir(request.path())
                    .process_group(0)
                    .stdin(Stdio::null())
                    .stdout(out)
                    .stderr(err)
                    .env("GIT_TERMINAL_PROMPT", "0")
                    .spawn()
            });
        let child = match start {
            Ok(child) => child,
            Err(e) => {
                let _ = writeln!(file, "orq queue: cannot start: {e}");
                return Err(failed(format!(
                    "cannot start {} in {}: {e}",
                    self.program.display(),
                    request.path().display()
                )));
            }
        };
        // 5. Kept by its pid.
        let pid = child.id();
        self.children().insert(pid, (child, file));
        Ok(pid)
    }

    fn try_wait(&self, pid: u32) -> Result<Option<ChildExit>, ToolError> {
        let mut children = self.children();
        let Some((child, _)) = children.get_mut(&pid) else {
            return Err(failed(format!("no child with pid {pid}")));
        };
        match child.try_wait() {
            Ok(None) => Ok(None),
            Ok(Some(status)) => {
                let exit = match status.code() {
                    Some(code) => ChildExit::Code(code),
                    None => ChildExit::Signal(status.signal().unwrap_or(0)),
                };
                // The log's own handle, the one the child wrote to; an error is ignored.
                if let Some((_, mut log)) = children.remove(&pid) {
                    let _ = writeln!(log, "orq queue: pid {pid} ended with {exit}");
                }
                Ok(Some(exit))
            }
            Err(e) => {
                children.remove(&pid);
                Err(failed(format!("cannot wait for pid {pid}: {e}")))
            }
        }
    }
}
