//! Path text the core builds (item 083, ADR-011 stage 1).
//!
//! Every path the core builds joins its parts with `/`, on every OS, so its text is the same
//! on macOS, Linux and Windows. A path the core receives (one the user gave, or one git or an
//! adapter reports) keeps its text, `\` included.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// `join_with(base, part, std::path::MAIN_SEPARATOR)`.
pub fn join(base: &Path, part: impl AsRef<OsStr>) -> PathBuf {
    join_with(base, part, std::path::MAIN_SEPARATOR)
}

/// `base`, then `/`, then `part`, byte for byte. No `/` is added when `base` is empty (the
/// result is `part`) or its last byte is `/` or `separator` (an ASCII `separator`; a
/// non-ASCII one never matches). `part` is relative, its own parts joined with `/`.
pub fn join_with(base: &Path, part: impl AsRef<OsStr>, separator: char) -> PathBuf {
    let base = base.as_os_str();
    let ends_with_separator = match base.as_encoded_bytes().last() {
        None => true,
        Some(b'/') => true,
        Some(&last) => separator.is_ascii() && u32::from(last) == u32::from(separator),
    };
    let mut joined = OsString::from(base);
    if !ends_with_separator {
        joined.push("/");
    }
    joined.push(part.as_ref());
    PathBuf::from(joined)
}
