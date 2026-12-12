//! The support layer of ADR-011: OS-specific operations live behind cfg here.
//! Unix preserves the operations callers used; elsewhere operations refuse with
//! UNSUPPORTED and probes answer their safe value.
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]

use std::{
    ffi::OsStr,
    fs::{File, Metadata, OpenOptions},
    io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

pub const UNSUPPORTED: &str = "not supported on Windows yet; use WSL";
pub fn unsupported() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, UNSUPPORTED)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenFlags {
    pub private: bool,
    pub no_follow: bool,
    pub non_blocking: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupSignal {
    Probe,
    Term,
    Kill,
}
pub fn open(_options: &mut OpenOptions, _path: &Path, _flags: OpenFlags) -> io::Result<File> {
    Err(unsupported())
}
pub fn create_private_dir(_path: &Path) -> io::Result<()> {
    Err(unsupported())
}
pub fn make_private_dir(_path: &Path) -> io::Result<()> {
    Err(unsupported())
}
pub fn is_executable(_meta: &Metadata) -> bool {
    false
}
pub fn same_file(_a: &Metadata, _b: &Metadata) -> io::Result<bool> {
    Err(unsupported())
}
pub fn link_count(_meta: &Metadata) -> io::Result<u64> {
    Err(unsupported())
}
pub fn owner(_meta: &Metadata) -> io::Result<u32> {
    Err(unsupported())
}
pub fn read_exact_at(_file: &File, _buf: &mut [u8], _offset: u64) -> io::Result<()> {
    Err(unsupported())
}
pub fn write_all_at(_file: &File, _buf: &[u8], _offset: u64) -> io::Result<()> {
    Err(unsupported())
}
pub fn short_temp_dir() -> io::Result<PathBuf> {
    Err(unsupported())
}
pub fn own_group(_command: &mut Command) -> io::Result<()> {
    Err(unsupported())
}
pub fn set_arg0(_command: &mut Command, _name: &OsStr) -> io::Result<()> {
    Err(unsupported())
}
pub fn exit_signal(_status: &ExitStatus) -> Option<i32> {
    None
}
pub fn signal_group(_signal: GroupSignal, _pgid: u32) -> io::Result<ExitStatus> {
    Err(unsupported())
}
pub fn no_such_process(_pid: u32) -> bool {
    false
}
pub fn hangup_ignored() -> bool {
    false
}

pub mod links;
