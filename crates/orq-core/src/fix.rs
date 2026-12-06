//! Compile-only interface for item 015's RED.
use crate::*;
use std::path::Path;
use std::time::Duration;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FixReason {
    Ci,
    Review,
}
impl FixReason {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ci => "ci",
            Self::Review => "review",
        }
    }
    pub fn parse(_name: &str) -> Option<FixReason> {
        None
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiRecord {
    code: String,
    reason: String,
    failed: Vec<String>,
    log: String,
}
impl CiRecord {
    pub fn new(code: &str, reason: &str, failed: &[&str], log: &str) -> CiRecord {
        Self {
            code: code.into(),
            reason: reason.into(),
            failed: failed.iter().map(|s| (*s).into()).collect(),
            log: log.into(),
        }
    }
    pub fn code(&self) -> &str {
        &self.code
    }
    pub fn reason(&self) -> &str {
        &self.reason
    }
    pub fn failed(&self) -> &[String] {
        &self.failed
    }
    pub fn log(&self) -> &str {
        &self.log
    }
}
pub trait ShipcraftFix {
    fn ci_record(
        &self,
        git_dir: &Path,
        common_dir: &Path,
        branch: &str,
        head: &Sha,
    ) -> Result<Option<CiRecord>, ToolError>;
    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError>;
}
pub trait ReviewNotes {
    fn blocking_review(&self, number: u64, head: &Sha) -> Result<Option<String>, ToolError>;
}
pub trait VcsRange {
    fn changed_from(&self, from: &Sha) -> Result<Vec<String>, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixEvidence {
    reason: FixReason,
    head: Sha,
    status: CommitStatus,
    record: Option<CiRecord>,
    url: Option<String>,
    comment: Option<String>,
}
impl FixEvidence {
    pub fn ci(head: Sha, status: &CommitStatus, record: &CiRecord) -> FixEvidence {
        Self {
            reason: FixReason::Ci,
            head,
            status: status.clone(),
            record: Some(record.clone()),
            url: None,
            comment: None,
        }
    }
    pub fn review(head: Sha, status: &CommitStatus, url: &str, comment: &str) -> FixEvidence {
        Self {
            reason: FixReason::Review,
            head,
            status: status.clone(),
            record: None,
            url: Some(url.into()),
            comment: Some(comment.into()),
        }
    }
    pub fn reason(&self) -> FixReason {
        self.reason
    }
    pub fn head(&self) -> Sha {
        self.head
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixPrompt {
    item: ItemSpec,
    item_path: String,
    evidence: FixEvidence,
    round: u8,
    cap: u8,
    brief: Option<String>,
}
impl FixPrompt {
    pub fn new(
        item: &ItemSpec,
        item_path: &str,
        evidence: &FixEvidence,
        round: u8,
        cap: u8,
    ) -> FixPrompt {
        Self {
            item: item.clone(),
            item_path: item_path.into(),
            evidence: evidence.clone(),
            round,
            cap,
            brief: None,
        }
    }
    pub fn with_brief(mut self, brief: &str) -> FixPrompt {
        self.brief = Some(brief.into());
        self
    }
}
impl std::fmt::Display for FixPrompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stub")
    }
}
#[allow(dead_code)]
pub struct FixPorts<'a> {
    resume: &'a ResumePorts<'a>,
    shipcraft: &'a dyn ShipcraftFix,
    notes: &'a dyn ReviewNotes,
    range: &'a dyn VcsRange,
}
impl<'a> FixPorts<'a> {
    pub fn new(
        resume: &'a ResumePorts<'a>,
        shipcraft: &'a dyn ShipcraftFix,
        notes: &'a dyn ReviewNotes,
        range: &'a dyn VcsRange,
    ) -> FixPorts<'a> {
        Self {
            resume,
            shipcraft,
            notes,
            range,
        }
    }
}
pub fn run_with_fixes(
    _project: &str,
    _item: &str,
    _base: &str,
    _timeout: Duration,
    _poll: Duration,
    _ports: &FixPorts<'_>,
    _progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal> {
    Err(Refusal::new("orq", "stub", "stub", "stub"))
}
pub fn interrupted_fix_refusal(
    _signal: &str,
    _branch: &str,
    _pr: (u64, &str),
    _head: &Sha,
    _session: Option<(Phase, &str)>,
) -> Refusal {
    Refusal::new("orq", "stub", "stub", "stub")
}
