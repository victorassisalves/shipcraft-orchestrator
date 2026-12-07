//! Item 024: the queue file reader.
use orq_core::{QueueRefused, QueueSource, QueueSpec, Refusal};
use std::path::Path;

/// Reads a TOML queue file. Every read reads the file again.
#[derive(Debug, Clone, Default)]
pub struct QueueFile {
    _private: (),
}
impl QueueFile {
    pub fn new() -> QueueFile {
        Self { _private: () }
    }
}
impl QueueSource for QueueFile {
    fn read(&self, _file: &Path) -> Result<QueueSpec, QueueRefused> {
        Err(QueueRefused::new(
            Refusal::new("orq", "stub", "stub", "stub"),
            None,
        ))
    }
}
