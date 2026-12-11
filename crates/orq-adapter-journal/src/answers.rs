use orq_core::{PendingAnswer, PendingAnswerStore, ToolError};
use std::path::Path;
pub struct AnswerFiles {}
impl AnswerFiles {
    pub fn new(_folder: &Path) -> AnswerFiles {
        AnswerFiles {}
    }
}
impl PendingAnswerStore for AnswerFiles {
    fn answers(&self) -> Result<Vec<PendingAnswer>, ToolError> {
        Ok(Vec::new())
    }
    fn append(&self, _answer: &PendingAnswer) -> Result<(), ToolError> {
        Err(ToolError::Failed {
            what: "answers".into(),
            detail: String::new(),
        })
    }
}
