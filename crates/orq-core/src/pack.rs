//! Item 018 RED scaffolding. Rendering and hashing are deliberately stubs.
use crate::*;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PackKind {
    Red,
    Green,
    Mechanical,
    Fix,
}
impl PackKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Green => "green",
            Self::Mechanical => "mechanical",
            Self::Fix => "fix",
        }
    }
}
pub const PACK_MAX_BYTES: usize = 120_000;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackVersion {
    digits: &'static str,
}
impl PackVersion {
    pub fn of(_bytes: &[u8]) -> Self {
        Self {
            digits: "000000000000",
        }
    }
    pub fn as_str(&self) -> &str {
        self.digits
    }
}
impl std::fmt::Display for PackVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    kind: PackKind,
    item: ItemSpec,
    item_path: String,
    rules: Option<String>,
    blueprint: Option<String>,
    brief: Option<String>,
    env_names: Vec<String>,
    red: Option<(String, Option<Sha>)>,
    fix: Option<(FixEvidence, u8, u8)>,
    green_report: Option<String>,
}
impl Pack {
    pub fn new(kind: PackKind, item: &ItemSpec, item_path: &str) -> Self {
        Self {
            kind,
            item: item.clone(),
            item_path: item_path.into(),
            rules: None,
            blueprint: None,
            brief: None,
            env_names: vec![],
            red: None,
            fix: None,
            green_report: None,
        }
    }
    pub fn with_rules(mut self, text: &str) -> Self {
        self.rules = Some(text.into());
        self
    }
    pub fn with_blueprint(mut self, text: &str) -> Self {
        self.blueprint = Some(text.into());
        self
    }
    pub fn with_brief(mut self, text: &str) -> Self {
        self.brief = Some(text.into());
        self
    }
    pub fn with_env_names(mut self, names: &[&str]) -> Self {
        self.env_names = names.iter().map(|s| (*s).into()).collect();
        self
    }
    pub fn with_red(mut self, lock: &str, commit: Option<Sha>) -> Self {
        self.red = Some((lock.into(), commit));
        self
    }
    pub fn with_fix(mut self, evidence: &FixEvidence, round: u8, cap: u8) -> Self {
        self.fix = Some((evidence.clone(), round, cap));
        self
    }
    pub fn with_green_report(mut self, report: &str) -> Self {
        self.green_report = Some(report.into());
        self
    }
    pub fn kind(&self) -> PackKind {
        self.kind
    }
    pub fn text(&self) -> String {
        String::new()
    }
    pub fn prefix(&self) -> String {
        String::new()
    }
    pub fn version(&self) -> PackVersion {
        PackVersion::of(b"")
    }
    pub fn guides(&self) -> Vec<(String, PackVersion)> {
        vec![]
    }
}
pub trait PackFiles {
    fn text(&self, path: &str) -> Result<Option<String>, ToolError>;
    fn env_names(&self) -> Result<Vec<String>, ToolError>;
}
pub trait PackStore {
    fn keep(&self, common_dir: &Path, item: &str, pack: &Pack) -> Result<PathBuf, ToolError>;
}
