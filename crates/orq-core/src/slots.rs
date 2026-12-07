use crate::ToolError;
use std::path::{Path, PathBuf};

/// Which limit a slot counts toward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SlotKind {
    Session,
    Runner,
}
impl SlotKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Runner => "runner",
        }
    }
}

/// A slot held until this guard is dropped.
pub struct SlotGuard {
    kind: SlotKind,
    index: u32,
    path: PathBuf,
    release: Option<Box<dyn FnOnce() + Send>>,
}
impl SlotGuard {
    pub fn new(kind: SlotKind, index: u32, path: &Path, release: Box<dyn FnOnce() + Send>) -> Self {
        Self {
            kind,
            index,
            path: path.into(),
            release: Some(release),
        }
    }
    pub fn kind(&self) -> SlotKind {
        self.kind
    }
    pub fn index(&self) -> u32 {
        self.index
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
impl Drop for SlotGuard {
    fn drop(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}
impl std::fmt::Debug for SlotGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlotGuard")
            .field("kind", &self.kind)
            .field("index", &self.index)
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

/// Session and runner slots for one queue.
pub trait Slots {
    fn try_take(
        &self,
        kind: SlotKind,
        limit: u32,
        session_dir: &Path,
    ) -> Result<Option<SlotGuard>, ToolError>;
}
