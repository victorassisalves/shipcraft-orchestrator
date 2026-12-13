//! Item 117: read-only access to an item's agent events.
use orq_core::Refusal;
use serde_json::Value;
use std::{path::Path, time::Duration};

pub const WATCH_LIMIT: usize = 100;
pub const WATCH_LIMIT_MAX: usize = 1_000;
pub const FOLLOW_POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq)]
pub struct WatchPage {
    pub events: Vec<Value>,
    pub next: String,
    pub more: bool,
    pub live: bool,
    pub dropped_before: Option<u64>,
    pub sessions: Vec<Value>,
}

pub fn cursor(_text: &str) -> Option<u64> {
    None
}

pub fn watch(
    _file: &Path,
    _project: &str,
    _item: &str,
    _after: u64,
    _limit: usize,
) -> Result<WatchPage, Refusal> {
    Ok(WatchPage {
        events: Vec::new(),
        next: "0".into(),
        more: false,
        live: false,
        dropped_before: None,
        sessions: Vec::new(),
    })
}

pub fn follow(
    _file: &Path,
    _project: &str,
    _item: &str,
    _after: u64,
    _emit: &mut dyn FnMut(&Value) -> bool,
) -> Result<(), Refusal> {
    Ok(())
}

pub fn watch_text(_file: &Path, _project: &str, _item: &str, _page: &WatchPage) -> String {
    String::new()
}
