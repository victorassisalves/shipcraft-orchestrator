//! Item 037 RED stubs: the wrong-test repair contract.
use crate::*;
use std::path::{Path, PathBuf};
pub const WRONG_TEST_FILE: &str = "orq-wrong-test.json";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongTestReport {
    _private: (),
}
impl WrongTestReport {
    pub fn new(_test: &str, _reason: &str) -> Option<Self> {
        unimplemented!()
    }
    pub fn test(&self) -> &str {
        unimplemented!()
    }
    pub fn reason(&self) -> &str {
        unimplemented!()
    }
    pub fn cut(&self) -> bool {
        unimplemented!()
    }
}
impl PhasePrompt {
    pub fn with_wrong_test_report(self) -> Self {
        unimplemented!()
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairPrompt {
    _private: (),
}
impl RepairPrompt {
    pub fn new(
        _brief: &str,
        _item: &ItemSpec,
        _item_path: &str,
        _lock: &str,
        _red_commit: Option<Sha>,
        _report: &WrongTestReport,
    ) -> Self {
        unimplemented!()
    }
}
impl std::fmt::Display for RepairPrompt {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unimplemented!()
    }
}
pub trait WrongTestFiles {
    fn read(&self, root: &Path) -> Result<Option<WrongTestReport>, ToolError>;
}
pub trait WrongTestStore {
    fn keep_report(
        &self,
        root: &Path,
        common_dir: &Path,
        item: &str,
        attempt: u32,
    ) -> Result<PathBuf, ToolError>;
}
pub trait VcsStash {
    fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError>;
    fn stash_push(&self, message: &str) -> Result<(), ToolError>;
    fn stash_restore(&self, stash: &Sha) -> Result<(), ToolError>;
}
pub trait ShipcraftRedo {
    fn redo(&self) -> Result<Option<String>, ToolError>;
}
impl<'a> FixPorts<'a> {
    pub fn with_repairs(
        self,
        _files: &'a dyn WrongTestFiles,
        _store: &'a dyn WrongTestStore,
        _stash: &'a dyn VcsStash,
        _redo: &'a dyn ShipcraftRedo,
    ) -> Self {
        self
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRepair {
    _private: (),
}
impl PendingRepair {
    pub fn green_attempt(&self) -> u32 {
        unimplemented!()
    }
    pub fn lock(&self) -> Option<&str> {
        unimplemented!()
    }
    pub fn red_commit(&self) -> Option<Sha> {
        unimplemented!()
    }
    pub fn test(&self) -> Option<&str> {
        unimplemented!()
    }
    pub fn report(&self) -> Option<&str> {
        unimplemented!()
    }
    pub fn stash(&self) -> Option<Sha> {
        unimplemented!()
    }
}
pub fn pending_repair(_rows: &[JournalRow], _item: &str) -> Option<PendingRepair> {
    unimplemented!()
}
pub fn repairs_since_red(_rows: &[JournalRow], _item: &str) -> u32 {
    unimplemented!()
}
