//! Item 080: the shared v1 document interface, without files or a binary.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::json;
use shipmaster_app::json::{
    answer_document, pending_document, refusal_document, status_document, usage_document,
};
use shipmaster_core::{
    PendingAnswer, PendingChoice, PendingEvidence, PendingView, QueueLimits, QueueSpec, Refusal,
    Timestamp, ToolError, pending_view, refusal_arg, refusal_code, status_view,
};
use std::path::{Path, PathBuf};

const FILE: &str = "/work/queue.toml";
const AT: &str = "2026-01-05T11:00:00.000Z";
const ROW: &str = "2026-01-05T10:05:00.000Z";

fn t(text: &str) -> Timestamp {
    Timestamp::parse(text).unwrap()
}
fn spec() -> QueueSpec {
    QueueSpec::new(Path::new(FILE), &[], &[], QueueLimits::new(1, 2, 1), &[])
}
struct NoEvidence;
impl PendingEvidence for NoEvidence {
    fn common_dir(&self, project: &Path) -> Result<PathBuf, ToolError> {
        Ok(project.join(".git"))
    }
    fn item_file(&self, _project: &Path, _item: &str) -> Option<PathBuf> {
        None
    }
    fn is_file(&self, _path: &Path) -> bool {
        false
    }
    fn modified(&self, _path: &Path) -> Option<Timestamp> {
        None
    }
    fn head_text(&self, _path: &Path, _limit: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
    fn tail_text(&self, _path: &Path, _limit: u64) -> Result<Option<String>, ToolError> {
        Ok(None)
    }
}
fn empty_pending() -> PendingView {
    pending_view(
        &spec(),
        &status_view(&spec(), &[], &[], &[]),
        &NoEvidence,
        Path::new("orq"),
    )
}

#[test]
fn a_refusal_is_the_orq_error_document() {
    let refusal = Refusal::new(me!(), "queue file q.toml cannot be read", "y", "n")
        .with_code(refusal_code::QUEUE_FILE_MISSING)
        .with_arg(refusal_arg::FILE, "q.toml");
    assert_eq!(
        refusal_document("status", &refusal),
        json!({
            "schema": concat!(json_name!(), "-error"), "version": 1, "command": "status",
            "code": "queue_file_missing", "by": json_name!(),
            "what": "queue file q.toml cannot be read", "why": "y", "next": "n",
            "text": concat!(me!(), " refused: queue file q.toml cannot be read\nWhy: y\nNext: n"),
            "lines": [concat!(me!(), " refused: queue file q.toml cannot be read"), "Why: y", "Next: n"],
            "args": {"file": "q.toml"}
        })
    );
}

#[test]
fn a_tool_refusal_keeps_every_line() {
    let text = "shipcraft refused: x\nWhy: a\nb\nNext: c\nd";
    assert_eq!(
        refusal_document("report", &Refusal::verbatim(text).unwrap()),
        json!({
            "schema": concat!(json_name!(), "-error"), "version": 1, "command": "report",
            "code": "refused", "by": "shipcraft", "what": "x", "why": "a", "next": "c",
            "text": text,
            "lines": ["shipcraft refused: x", "Why: a", "b", "Next: c", "d"],
            "args": {}
        })
    );
}

#[test]
fn a_usage_line_is_the_usage_document() {
    let line = concat!(me!(), ": usage: ", me!(), " pending <file> [--json]");
    assert_eq!(
        usage_document("pending", line),
        json!({
            "schema": concat!(json_name!(), "-error"), "version": 1, "command": "pending", "code": "usage",
            "by": json_name!(), "what": concat!(me!(), " pending <file> [--json]"), "why": "", "next": "",
            "text": line, "lines": [line], "args": {}
        })
    );
}

#[test]
fn a_usage_line_without_the_prefix_is_its_own_what() {
    let line = concat!("usage: ", me!(), " status <file>");
    let document = usage_document("status", line);
    assert_eq!(document["what"], line);
    assert_eq!(document["text"], line);
}

#[test]
fn an_empty_queue_is_an_orq_status_document() {
    assert_eq!(
        status_document(&spec(), &status_view(&spec(), &[], &[], &[])),
        json!({
            "schema": concat!(json_name!(), "-status"), "version": 1, "file": FILE,
            "limits": {
                "wip": {"used": 0, "allowed": 1},
                "sessions": {"used": 0, "allowed": 2},
                "runners": {"used": 0, "allowed": 1}
            },
            "projects": [], "slots": {"sessions": [], "runners": []},
            "entries": [], "item_locks_error": null
        })
    );
}

#[test]
fn an_empty_queue_is_an_orq_pending_document() {
    assert_eq!(
        pending_document(&empty_pending()),
        json!({
            "schema": concat!(json_name!(), "-pending"), "version": 1, "file": FILE,
            "count": 0, "held": 0, "entries": []
        })
    );
}

#[test]
fn an_answer_is_the_orq_answer_document() {
    let answer = PendingAnswer::new("p1/002", Some(t(ROW)), PendingChoice::Retry, t(AT));
    let text = concat!(me!(), ": answered p1/002: retry");
    assert_eq!(
        answer_document(&empty_pending(), &answer, text),
        json!({
            "schema": concat!(json_name!(), "-answer"), "version": 1, "file": FILE,
            "answer": {"id": "p1/002", "choice": "retry", "at_row": ROW, "at": AT},
            "text": text
        })
    );
}

#[test]
fn an_answer_with_no_row_has_a_null_at_row() {
    let answer = PendingAnswer::new("p1/002", None, PendingChoice::Hold, t(AT));
    assert_eq!(
        answer_document(&empty_pending(), &answer, "t")["answer"],
        json!({"id": "p1/002", "choice": "hold", "at_row": null, "at": AT})
    );
}
