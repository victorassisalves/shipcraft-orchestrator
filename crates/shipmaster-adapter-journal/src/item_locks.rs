//! Item 027: the item locks of one queue file, as OS file locks on
//! `<folder>/items/<project>-<id>.lock`, whose text names the holder's pid, the item and its
//! areas. The text is kept after a release; the next take rewrites it whole.
//! Item 098: beside them, `<folder>/steps/<project>-<id>.step` records the step of the run
//! that holds the item lock; a take removes an earlier one.

use serde_json::{Map, Value, json};
use shipmaster_core::{
    Areas, ItemHolder, ItemLockGuard, ItemLockState, ItemLockTake, ItemLocks, RunStep, Timestamp,
    ToolError,
};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

/// The holder line's schema version.
const VERSION: u64 = 1;
/// The longest holder text accepted; one more byte is read to tell a longer one.
const MAX_TEXT: u64 = 4096;

/// The item locks `<folder>/items/<project>-<id>.lock` (item 027).
pub struct ItemLockFiles {
    folder: PathBuf,
}

impl ItemLockFiles {
    /// Item 098: records `step` for the lock of `project`'s item `id` that this process
    /// holds, in `<folder>/steps/<project>-<id>.step`, renamed over its name.
    pub fn write_step(&self, project: &str, id: &str, step: RunStep) -> Result<(), ToolError> {
        let step_failed = |detail: String| ToolError::Failed {
            what: "item step".into(),
            detail,
        };
        self.path(project, id).map_err(|e| match e {
            ToolError::Failed { detail, .. } => step_failed(detail),
            other => other,
        })?;
        let steps = self.steps();
        shipmaster_platform::links::real_root(&self.folder).map_err(step_failed)?;
        match shipmaster_platform::create_private_dir(&steps) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(step_failed(format!(
                    "cannot create {}: {e}",
                    steps.display()
                )));
            }
        }
        shipmaster_platform::links::real_root(&steps).map_err(step_failed)?;
        let path = steps.join(format!("{project}-{id}.step"));
        let tmp = steps.join(format!("{project}-{id}.step.tmp"));
        let line = format!(
            "{{\"v\":{VERSION},\"pid\":{},\"step\":\"{}\"}}\n",
            std::process::id(),
            step.name()
        );
        // Item 101: a folder at the temp file is refused; any other file that is not a
        // regular one (a FIFO, a socket, a device, a link) is a leftover and is removed.
        let not_regular = || {
            step_failed(format!(
                "cannot write {}: {} is not a regular file",
                path.display(),
                tmp.display()
            ))
        };
        match fs::symlink_metadata(&tmp) {
            Ok(meta) if meta.is_dir() => return Err(not_regular()),
            Ok(meta) if !meta.is_file() => {
                fs::remove_file(&tmp).map_err(|e| {
                    step_failed(format!(
                        "cannot write {}: cannot remove {}: {e}",
                        path.display(),
                        tmp.display()
                    ))
                })?;
            }
            _ => {}
        }
        let file = shipmaster_platform::open(
            OpenOptions::new().write(true).create(true).truncate(true),
            &tmp,
            crate::NO_FOLLOW_NO_WAIT,
        )
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            step_failed(format!("cannot write {}: {e}", path.display()))
        })?;
        if !file.metadata().is_ok_and(|meta| meta.file_type().is_file()) {
            return Err(not_regular());
        }
        let written = (&file)
            .write_all(line.as_bytes())
            .and_then(|()| fs::rename(&tmp, &path));
        written.map_err(|e| {
            let _ = fs::remove_file(&tmp);
            step_failed(format!("cannot write {}: {e}", path.display()))
        })
    }

    /// Holds it; touches nothing. `folder`: `QueueSpec::folder()`, absolute (item 024).
    pub fn new(folder: &Path) -> ItemLockFiles {
        Self {
            folder: folder.into(),
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn items(&self) -> PathBuf {
        self.folder.join("items")
    }

    fn steps(&self) -> PathBuf {
        self.folder.join("steps")
    }

    /// The checks shared by `take` and `probe`, then the lock file's path.
    fn path(&self, project: &str, id: &str) -> Result<PathBuf, ToolError> {
        if !self.folder.is_absolute() {
            return Err(failed(format!(
                "item lock folder {} is not absolute",
                self.folder.display()
            )));
        }
        if !valid(project, |c| c == '-') {
            return Err(failed(format!(
                "project name {} is not 1 to 40 of a to z, 0 to 9 and -, starting with a letter or digit",
                project.escape_debug()
            )));
        }
        if !valid(id, |c| c == '_') {
            return Err(failed(format!(
                "item id {} is not 1 to 40 of a to z, 0 to 9 and _, starting with a letter or digit",
                id.escape_debug()
            )));
        }
        Ok(self.items().join(format!("{project}-{id}.lock")))
    }
}

/// 1 to 40 of `a` to `z`, `0` to `9` and the `extra` characters, first a letter or a digit.
fn valid(name: &str, extra: impl Fn(char) -> bool) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    (1..=40).contains(&name.len())
        && name.chars().next().is_some_and(plain)
        && name.chars().all(|c| plain(c) || extra(c))
}

fn valid_area(name: &str) -> bool {
    valid(name, |c| c == '-' || c == '_')
}

fn failed(detail: String) -> ToolError {
    ToolError::Failed {
        what: "item lock".into(),
        detail,
    }
}

/// `*` for the whole project, else the names joined by `,`.
fn areas_text(areas: &Areas) -> String {
    if areas.is_whole() {
        "*".into()
    } else {
        areas.names().join(",")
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

/// The step a step file's text records for `pid` (item 098).
fn recorded_step(text: &[u8], pid: u32) -> Option<RunStep> {
    if text.len() as u64 > MAX_TEXT {
        return None;
    }
    let (b'\n', body) = text.split_last()? else {
        return None;
    };
    if body.contains(&b'\n') || body.contains(&b'\r') {
        return None;
    }
    let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(body) else {
        return None;
    };
    if object.len() != 3
        || object.get("v").and_then(Value::as_u64) != Some(VERSION)
        || object.get("pid").and_then(Value::as_u64) != Some(u64::from(pid))
    {
        return None;
    }
    object
        .get("step")
        .and_then(Value::as_str)
        .and_then(RunStep::parse)
}

/// The holder a text names, when it is a line orq wrote for this `project` and `id`.
fn holder(text: &[u8], project: &str, id: &str) -> Option<ItemHolder> {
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
    fields(&object, project, id)
}

fn fields(object: &Map<String, Value>, project: &str, id: &str) -> Option<ItemHolder> {
    if object.get("v").and_then(Value::as_u64) != Some(VERSION) {
        return None;
    }
    let pid = object
        .get("pid")
        .and_then(Value::as_u64)
        .filter(|pid| (2..=2_147_483_647).contains(pid))
        .and_then(|pid| u32::try_from(pid).ok())?;
    if object.get("project").and_then(Value::as_str) != Some(project)
        || object.get("id").and_then(Value::as_str) != Some(id)
    {
        return None;
    }
    let areas = object.get("areas").and_then(Value::as_str)?;
    let areas = if areas == "*" {
        Areas::whole()
    } else {
        let names: Vec<&str> = areas.split(',').collect();
        if !names.iter().all(|name| valid_area(name)) {
            return None;
        }
        Areas::named(&names)
    };
    let since = object
        .get("since")
        .and_then(Value::as_str)
        .and_then(Timestamp::parse)?;
    Some(ItemHolder::new(pid, project, id, areas, since))
}

impl ItemLocks for ItemLockFiles {
    fn step(&self, project: &str, id: &str, holder: &ItemHolder) -> Option<RunStep> {
        self.path(project, id).ok()?;
        let path = self.steps().join(format!("{project}-{id}.step"));
        let file = shipmaster_platform::open(
            OpenOptions::new().read(true),
            &path,
            crate::NO_FOLLOW_NO_WAIT,
        )
        .ok()?;
        if !file.metadata().ok()?.file_type().is_file() {
            return None;
        }
        recorded_step(&read_text(&file)?, holder.pid())
    }

    fn take(
        &self,
        project: &str,
        id: &str,
        areas: &Areas,
        since: Timestamp,
    ) -> Result<ItemLockTake, ToolError> {
        let path = self.path(project, id)?;
        if let Some(bad) = areas.names().iter().find(|name| !valid_area(name)) {
            return Err(failed(format!(
                "area {} is not 1 to 40 of a to z, 0 to 9, - and _, starting with a letter or digit",
                bad.escape_debug()
            )));
        }
        let items = self.items();
        shipmaster_platform::links::real_root(&self.folder).map_err(failed)?;
        match shipmaster_platform::create_private_dir(&items) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(failed(format!("cannot create {}: {e}", items.display())));
            }
        }
        shipmaster_platform::links::real_root(&items).map_err(failed)?;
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
            Err(TryLockError::WouldBlock) => {
                return match file.try_lock_shared() {
                    Err(TryLockError::WouldBlock) => {
                        let holder = read_text(&file).and_then(|t| holder(&t, project, id));
                        Ok(ItemLockTake::Held { path, holder })
                    }
                    Ok(()) => {
                        let _ = file.unlock();
                        Ok(ItemLockTake::Read { path })
                    }
                    Err(TryLockError::Error(e)) => Err(cannot_take(e)),
                };
            }
            Err(TryLockError::Error(e)) => return Err(cannot_take(e)),
        }
        let line = format!(
            "{}\n",
            json!({
                "v": VERSION,
                "pid": std::process::id(),
                "project": project,
                "id": id,
                "areas": areas_text(areas),
                "since": since.to_string(),
            })
        );
        let written = file
            .set_len(0)
            .and_then(|()| shipmaster_platform::write_all_at(&file, line.as_bytes(), 0));
        if let Err(e) = written {
            let _ = file.set_len(0);
            let _ = file.unlock();
            return Err(failed(format!("cannot write {shown}: {e}")));
        }
        // Item 098: an earlier run's step is not this run's; a linked `steps/` is left alone.
        let steps = self.steps();
        if shipmaster_platform::links::real_root(&steps).is_ok() {
            let _ = fs::remove_file(steps.join(format!("{project}-{id}.step")));
        }
        let release = Box::new(move || {
            let _ = file.unlock();
            drop(file);
        });
        Ok(ItemLockTake::Taken(ItemLockGuard::new(&path, release)))
    }

    fn probe(&self, project: &str, id: &str) -> Result<Option<ItemLockState>, ToolError> {
        let path = self.path(project, id)?;
        let shown = path.display();
        let cannot_read = |e: std::io::Error| failed(format!("cannot read {shown}: {e}"));
        let not_regular = || failed(format!("cannot read {shown}: not a regular file"));
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(cannot_read(e)),
        }
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(cannot_read(e)),
        };
        match file.metadata() {
            Ok(meta) if !meta.file_type().is_file() => return Err(not_regular()),
            Ok(_) => {}
            Err(e) => return Err(cannot_read(e)),
        }
        let held = match file.try_lock_shared() {
            Ok(()) => false,
            Err(TryLockError::WouldBlock) => true,
            Err(TryLockError::Error(e)) => return Err(cannot_read(e)),
        };
        let holder = read_text(&file).and_then(|t| holder(&t, project, id));
        drop(file);
        Ok(Some(ItemLockState::new(held, holder)))
    }
}

/// The held item locks of the folder (item 030): each `<project>-<id>.lock` whose name
/// item 027's rules accept, probed; other names are skipped. Nothing is created.
impl shipmaster_core::ItemLockList for ItemLockFiles {
    fn held_items(&self) -> Result<Vec<(String, String)>, ToolError> {
        if !self.folder.is_absolute() {
            return Err(failed(format!(
                "item lock folder {} is not absolute",
                self.folder.display()
            )));
        }
        let items = self.items();
        let entries = match fs::read_dir(&items) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => {
                return Err(failed(format!("cannot list {}: {e}", items.display())));
            }
        };
        let mut held = Vec::new();
        for entry in entries {
            let entry =
                entry.map_err(|e| failed(format!("cannot list {}: {e}", items.display())))?;
            let name = entry.file_name();
            let Some(stem) = name.to_str().and_then(|n| n.strip_suffix(".lock")) else {
                continue;
            };
            let Some((project, id)) = stem.rsplit_once('-') else {
                continue;
            };
            if !valid(project, |c| c == '-') || !valid(id, |c| c == '_') {
                continue;
            }
            if let Some(state) = self.probe(project, id)?
                && state.held()
            {
                held.push((project.to_string(), id.to_string()));
            }
        }
        held.sort();
        Ok(held)
    }
}
