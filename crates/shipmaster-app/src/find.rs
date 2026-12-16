//! Find a listed queue for a working directory (item 142).
use crate::rules::Environment;
use shipmaster_core::Refusal;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub fn home_folder(_home: Option<OsString>) -> Option<PathBuf> {
    None
}
pub fn queue_file(
    _command: &str,
    _home: Option<&Path>,
    _cwd: &Path,
    _env: &Environment,
) -> Result<Option<PathBuf>, Refusal> {
    Ok(None)
}
