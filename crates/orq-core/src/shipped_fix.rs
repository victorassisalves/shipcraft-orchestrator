//! Item 040: additive interface stubs for the RED contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseTag(String);
impl ReleaseTag {
    pub fn parse(_text: &str) -> Option<ReleaseTag> {
        unimplemented!("item 040: release tag parser")
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedAt(String);
impl ReportedAt {
    pub fn parse(_text: &str) -> Option<ReportedAt> {
        unimplemented!("item 040: reported time parser")
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShippedFix {
    release: Option<ReleaseTag>,
    reported_at: Option<ReportedAt>,
}
impl ShippedFix {
    pub fn new(release: Option<ReleaseTag>, reported_at: Option<ReportedAt>) -> ShippedFix {
        Self {
            release,
            reported_at,
        }
    }
    pub fn release(&self) -> Option<&ReleaseTag> {
        self.release.as_ref()
    }
    pub fn reported_at(&self) -> Option<&ReportedAt> {
        self.reported_at.as_ref()
    }
    pub fn red_args(&self) -> Vec<String> {
        unimplemented!("item 040: fix RED arguments")
    }
}
impl std::fmt::Display for ShippedFix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shipcraft red {}", self.red_args().join(" "))
    }
}
