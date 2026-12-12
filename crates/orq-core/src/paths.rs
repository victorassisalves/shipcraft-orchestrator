use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// `join_with(base, part, std::path::MAIN_SEPARATOR)`.
pub fn join(base: &Path, part: impl AsRef<OsStr>) -> PathBuf {
    join_with(base, part, std::path::MAIN_SEPARATOR)
}

/// Appends a relative part with a slash, preserving the base's bytes.
pub fn join_with(_base: &Path, _part: impl AsRef<OsStr>, _separator: char) -> PathBuf {
    PathBuf::new()
}
