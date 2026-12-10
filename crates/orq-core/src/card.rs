//! Item 052: discovery card contract (RED stubs).
use crate::{BranchFiles, ItemSource, ItemSpec, ItemTexts, Refusal, VcsRead};
use std::path::Path;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiscoveryGap {
    Unread,
    Section,
    Problem,
    Signal,
    Criteria,
}
impl DiscoveryGap {
    pub fn name(self) -> &'static str {
        ""
    }
    pub fn text(self) -> &'static str {
        ""
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryCard {
    gaps: Vec<DiscoveryGap>,
    criteria: u32,
}
impl DiscoveryCard {
    pub fn new(_section: bool, _problem: bool, _signal: bool, _criteria: u32) -> DiscoveryCard {
        Self {
            gaps: Vec::new(),
            criteria: 0,
        }
    }
    pub fn unread() -> DiscoveryCard {
        Self {
            gaps: Vec::new(),
            criteria: 0,
        }
    }
    pub fn gaps(&self) -> &[DiscoveryGap] {
        &self.gaps
    }
    pub fn criteria(&self) -> u32 {
        self.criteria
    }
    pub fn complete(&self) -> bool {
        self.gaps.is_empty()
    }
    pub fn text(&self) -> String {
        String::new()
    }
}
pub fn start_spec(
    _items: &dyn ItemSource,
    _vcs: &dyn VcsRead,
    _files: &dyn BranchFiles,
    _texts: &dyn ItemTexts,
    _item: &str,
    _base: Option<&str>,
) -> Option<ItemSpec> {
    None
}
pub fn card_refusal(_spec: &ItemSpec, _name: &str, _file: &Path) -> Option<Refusal> {
    None
}
