//! Shared read use cases (item 094); RED stubs.
use crate::rules::Environment;
use orq_core::{
    BaseFetch, BaseState, Numbers, PendingAnswer, PendingChoice, PendingView, ProjectView,
    QueueProject, QueueSpec, Refusal, StatusView, Timestamp, ToolError,
};
use std::path::Path;

/// A queue file read: its spec and its view (item 028).
#[derive(Debug, Clone, PartialEq)]
pub struct QueueRead {
    pub spec: QueueSpec,
    pub view: StatusView,
}

/// What `orq answer` wrote: the view it answered from, the answer, and its line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub view: PendingView,
    pub answer: PendingAnswer,
    pub text: String,
}

/// Reads without writing, taking a run lock or fetching (item 028).
pub fn status(_file: &Path) -> Result<QueueRead, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}

/// Reads the pending view; `program` names the commands it offers (item 053).
pub fn pending(_file: &Path, _program: &Path) -> Result<PendingView, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}

/// Appends an answer under the answers' lock; refused in agent sessions (items 069 and 082).
pub fn answer(
    _file: &Path,
    _id: &str,
    _choice: PendingChoice,
    _program: &Path,
    _env: &Environment,
) -> Result<Answered, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}

/// Reads report numbers, including notices (items 019 and 041).
pub fn report(_project: &str, _item: Option<&str>) -> Result<Numbers, Refusal> {
    Err(Refusal::new("orq", "", "", ""))
}

/// Drops answers dated after `now`, preserving the others' order (item 069).
pub fn current_answers(answers: Vec<PendingAnswer>, _now: Timestamp) -> Vec<PendingAnswer> {
    answers
}

/// Public until `orq queue`'s use case moves to `orq-app` (items 028, 030 and 064).
pub fn gather_projects(_spec: &QueueSpec, _extra: &[(&str, &str)]) -> Vec<ProjectView> {
    Vec::new()
}

/// Public until `orq queue`'s use case moves: fetches one project's base (item 031).
pub struct GitBaseFetch;
impl BaseFetch for GitBaseFetch {
    fn fetch(&self, _project: &QueueProject, _base: &str) -> Result<BaseState, ToolError> {
        Err(ToolError::Failed {
            what: "git fetch".into(),
            detail: String::new(),
        })
    }
}
