//! Item 068: orq's own files refuse a symlink before the write (spec-06 point 3).
//!
//! Below a trusted root (a git dir as git prints it, or the queue folder), each folder is
//! checked for a symlink before it is used or made and again after, and each file orq opens
//! there is opened with `O_NOFOLLOW`. A link put on a folder between the check and the use
//! is not caught (item 068's Limits, L1): that needs `openat`, which `std` lacks.
//!
//! The core does no file I/O and an adapter depends only on the core, so this file is
//! copied, the same, in `crates/orq-adapter-journal/src/links.rs` and
//! `crates/orq-adapter-agent/src/links.rs`: an item that changes one changes both.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// Why a guarded path cannot be used.
#[derive(Debug)]
pub(crate) enum Refused {
    /// The part, relative to the root with `/` between names, is a symlink.
    Link(String),
    /// Any other error, unchanged.
    Io(io::Error),
}

impl Refused {
    /// The detail after the site's prefix: `<prefix>: <part> is a symlink` or
    /// `<prefix>: <error>`.
    pub(crate) fn detail(&self, prefix: &str) -> String {
        match self {
            Refused::Link(part) => format!("{prefix}: {part} is a symlink"),
            Refused::Io(e) => format!("{prefix}: {e}"),
        }
    }
}

impl From<io::Error> for Refused {
    fn from(e: io::Error) -> Refused {
        Refused::Io(e)
    }
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Makes each folder of `below` under `root` in order, refusing a part that is a symlink
/// before it is made or used and again after. Returns `root/below`.
pub(crate) fn folders(root: &Path, below: &str) -> Result<PathBuf, Refused> {
    let mut part = String::new();
    for name in below.split('/').filter(|name| !name.is_empty()) {
        if !part.is_empty() {
            part.push('/');
        }
        part.push_str(name);
        let path = root.join(&part);
        if is_link(&path) {
            return Err(Refused::Link(part));
        }
        fs::create_dir_all(&path)?;
        if is_link(&path) {
            return Err(Refused::Link(part));
        }
    }
    Ok(root.join(below))
}

/// Opens `root/leaf` with `options` and `O_NOFOLLOW`, refusing a symlink there, dangling or
/// not, before the open and, through `ELOOP`, at it.
pub(crate) fn open(options: &mut OpenOptions, root: &Path, leaf: &str) -> Result<File, Refused> {
    let path = root.join(leaf);
    if is_link(&path) {
        return Err(Refused::Link(leaf.to_owned()));
    }
    options
        .custom_flags(libc::O_NOFOLLOW)
        .open(&path)
        .map_err(|e| {
            if e.raw_os_error() == Some(libc::ELOOP) {
                Refused::Link(leaf.to_owned())
            } else {
                Refused::Io(e)
            }
        })
}

/// Refuses a root orq owns that is a symlink: the detail `<root> is a symlink`.
///
/// The root is checked without trailing separators or `.` components: `link/` and `link/.`
/// make the system follow the link before it reads the metadata, so the last name is read
/// as written. Canonicalizing would erase the link instead.
pub(crate) fn real_root(root: &Path) -> Result<(), String> {
    let last: PathBuf = root.components().collect();
    match fs::symlink_metadata(&last) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err(format!("{} is a symlink", root.display()))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot read {}: {e}", root.display())),
    }
}

/// Whether an open error is `ELOOP`, which `O_NOFOLLOW` gives on a symlink.
pub(crate) fn is_loop(e: &io::Error) -> bool {
    e.raw_os_error() == Some(libc::ELOOP)
}
