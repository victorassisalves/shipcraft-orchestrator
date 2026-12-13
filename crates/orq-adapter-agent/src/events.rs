//! Item 116: queue item session events (RED stubs).
use std::path::{Path, PathBuf};

/// The maximum bytes retained in a session file.
pub const EVENTS_CAP: usize = 1024 * 1024;
/// The maximum characters in a summary.
pub const SUMMARY_CHARS: usize = 300;
/// The maximum characters in event text.
pub const TEXT_CHARS: usize = 2_000;
/// The number of session files retained per item.
pub const KEPT_SESSIONS: usize = 3;
/// Replacement for a masked secret.
pub const MASK: &str = "[masked]";

/// Masks secrets before events are written.
pub fn mask(text: &str, _secrets: &[String]) -> String {
    text.to_owned()
}

/// Where the sessions of one queue item write events.
#[derive(Clone)]
pub struct ItemEvents {
    _folder: PathBuf,
    _key: String,
}
impl ItemEvents {
    /// Events live under `<folder>/events/<key>/`.
    pub fn new(folder: &Path, key: &str) -> ItemEvents {
        Self {
            _folder: folder.to_owned(),
            _key: key.to_owned(),
        }
    }
}
