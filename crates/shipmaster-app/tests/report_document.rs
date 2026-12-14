//! Item 094: the report document is available without the CLI or external tools.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::json;
use shipmaster_app::json::report_document;
use shipmaster_core::{
    JournalRead, JournalReader, NOT_MEASURED, Numbers, ToolError, VcsDirs, journal_numbers,
};
use std::path::{Path, PathBuf};

const JOURNAL: &str = "/work/p/.git/orq/journal.jsonl";
struct Dirs;
impl VcsDirs for Dirs {
    fn git_dir(&self) -> Result<PathBuf, ToolError> {
        Ok("/work/p/.git".into())
    }
    fn common_dir(&self) -> Result<PathBuf, ToolError> {
        Ok("/work/p/.git".into())
    }
}
struct EmptyJournal;
impl JournalReader for EmptyJournal {
    fn read(&self, _common_dir: &Path) -> Result<Option<JournalRead>, ToolError> {
        Ok(Some(JournalRead::new(JOURNAL, vec![], vec![])))
    }
}
fn empty() -> Numbers {
    journal_numbers("/work/p", None, &Dirs, &EmptyJournal).unwrap()
}

#[test]
fn an_empty_journal_is_the_orq_report_document() {
    assert_eq!(
        report_document(&empty()),
        json!({
            "schema": concat!(json_name!(), "-report"), "version": 1, "journal": JOURNAL,
            "skipped_lines": [], "items": [], "not_measured": NOT_MEASURED,
            "shipcraft": null
        })
    );
}

#[test]
fn a_project_without_shipcraft_says_why() {
    assert_eq!(
        report_document(&empty().with_delivery(Ok(None)))["shipcraft"],
        json!({
            "used": false, "measured": false,
            "reason": concat!("the project has no .shipcraft.toml, so ", me!(), " did not run shipcraft report"),
            "skipped_lines": [], "items": []
        })
    );
}

#[test]
fn a_failed_shipcraft_report_says_what_failed() {
    let numbers = empty().with_delivery(Err(ToolError::Failed {
        what: "shipcraft report".into(),
        detail: "boom".into(),
    }));
    assert_eq!(
        report_document(&numbers)["shipcraft"],
        json!({
            "used": true, "measured": false, "reason": "shipcraft report failed: boom",
            "skipped_lines": [], "items": []
        })
    );
}
