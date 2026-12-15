//! Item 134: interfaces for the RED contract.
use crate::{ClosedRow, DeliveryRead, ProjectView, Refusal, Timestamp, ToolError};
use std::path::Path;

pub trait ClosedRows {
    fn append_closed(
        &self,
        common_dir: &Path,
        rows: &[(ClosedRow, usize)],
    ) -> Result<ClosedAppend, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosedAppend {
    Written(Vec<bool>),
    Changed(Vec<String>),
}
#[derive(Debug, Clone, PartialEq)]
pub enum CloseEvidence {
    Pr(u64),
    Report(Result<Option<DeliveryRead>, ToolError>),
}
pub fn close_open_ids<'a>(
    _project: &ProjectView,
    _ids: &[&'a str],
) -> Result<Vec<&'a str>, Refusal> {
    Ok(vec![])
}
pub fn close_rows(
    _project: &ProjectView,
    _ids: &[&str],
    _evidence: &CloseEvidence,
    _at: Timestamp,
) -> Result<Vec<(ClosedRow, usize)>, Refusal> {
    Ok(vec![])
}
pub fn close_session_refusal(_marker: &str) -> Refusal {
    Refusal::new("shipmaster", "", "", "")
}
