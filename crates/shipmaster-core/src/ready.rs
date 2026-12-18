//! The ready card (item 102): RED stubs.
use crate::ItemSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GapOwner {
    Owner,
    Pm,
    Prep,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ReadyGap {
    Unread,
    TitleMissing,
    TitleTooLong,
    TitleIsId,
    Lane,
    Area,
    Section,
    Problem,
    Signal,
    Process,
    Criteria,
    CriteriaNumbering,
    Choices,
    FrozenInterface,
    Placeholders,
    Gate,
    GateAnchor,
    GateResult,
    GateLines,
    LinesOver,
    GateCases,
    CasesOver,
    Adversarial,
}
impl ReadyGap {
    pub const ALL: &'static [ReadyGap] = &[];
    pub fn code(self) -> &'static str {
        ""
    }
    pub fn owner(self) -> GapOwner {
        GapOwner::Prep
    }
    pub fn behavior_only(self) -> bool {
        false
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSource {
    pub url: String,
    pub label: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GateRecord {
    pub anchor: Option<String>,
    pub result: Option<String>,
    pub cases: Option<u32>,
    pub product_lines: Option<u32>,
    pub adversarial: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadyFacts {
    pub title_prefix: bool,
    pub lane_line: bool,
    pub area_names: bool,
    pub process: bool,
    pub criteria_numbers: Vec<String>,
    pub choices: bool,
    pub fill_markers: u32,
    pub gate_section: bool,
    pub gate: GateRecord,
    pub source: Option<CardSource>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadyLimits {
    pub title: u32,
    pub cases: u32,
    pub lines: u32,
    pub overrun_percent: u32,
}
impl Default for ReadyLimits {
    fn default() -> Self {
        Self {
            title: 0,
            cases: 0,
            lines: 0,
            overrun_percent: 1,
        }
    }
}
impl ReadyLimits {
    pub fn weighted_hundredths(&self, _measured: u32) -> u64 {
        0
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyCard {
    gaps: Vec<ReadyGap>,
}
impl ReadyCard {
    pub fn judge(_spec: &ItemSpec, _limits: ReadyLimits) -> ReadyCard {
        Self::unread()
    }
    pub fn unread() -> ReadyCard {
        Self {
            gaps: vec![ReadyGap::Unread],
        }
    }
    pub fn gaps(&self) -> &[ReadyGap] {
        &self.gaps
    }
    pub fn complete(&self) -> bool {
        self.gaps.is_empty()
    }
    pub fn gap_text(&self, _gap: ReadyGap) -> Option<&str> {
        None
    }
    pub fn text(&self) -> String {
        String::new()
    }
}
impl ItemSpec {
    pub fn with_ready_facts(self, _facts: ReadyFacts) -> ItemSpec {
        self
    }
    pub fn ready_facts(&self) -> &ReadyFacts {
        &self.ready_facts
    }
}
