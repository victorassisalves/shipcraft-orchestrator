//! `orq answer <file> <id> retry|hold [--json]` (items 069 and 082): a person answers one entry that
//! `orq pending <file>` lists. The answer is one line appended to `<file>.orq/answers.jsonl`
//! under an exclusive lock; an agent session never answers.

use orq_adapter_agent::SESSION_MARKER;
use orq_adapter_item_files::QueueFile;
use orq_adapter_journal::AnswerFiles;
use orq_core::{
    ANSWER_SCHEMA, ANSWER_VERSION, PendingAnswerStore, PendingChoice, QueueSource, Refusal,
    WallClock, pending_answer, pending_answer_session_refusal, pending_answer_store_refusal,
    pending_answered_text, pending_view,
};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ANSWER_USAGE: &str = "orq: usage: orq answer <file> <id> retry|hold [--json]";

pub(crate) fn answer(args: &[String]) -> ExitCode {
    // Item 082: `--json` may stand anywhere and repeat; the others are positional.
    let json = args.iter().any(|arg| arg == "--json");
    let positional: Vec<&String> = args.iter().filter(|arg| *arg != "--json").collect();
    let [file, id, choice] = positional[..] else {
        return usage(json);
    };
    if positional.iter().any(|arg| arg.starts_with('-')) {
        return usage(json);
    }
    let Some(choice) = PendingChoice::parse(choice) else {
        return usage(json);
    };
    let refuse = |refusal: &Refusal| crate::refuse("answer", json, refusal);
    if std::env::var_os(SESSION_MARKER).is_some() {
        return refuse(&pending_answer_session_refusal(SESSION_MARKER));
    }
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => return refuse(refused.refusal()),
    };
    let store = AnswerFiles::new(&spec.folder());
    if let Err(e) = store.answers() {
        return refuse(&pending_answer_store_refusal(spec.file(), &e));
    }
    // The clock is read before the view: a run that takes the item lock after the view
    // records a `since` not older than this answer, so it spends a `retry`.
    let at = crate::SystemClock.now();
    let view = crate::queue_view(&spec);
    let program = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .unwrap_or_else(|_| PathBuf::from("orq"));
    let pending = pending_view(&spec, &view, &crate::pending::EvidenceFiles, &program);
    let answer = match pending_answer(&pending, id, choice, at) {
        Ok(answer) => answer,
        Err(refusal) => return refuse(&refusal),
    };
    if let Err(e) = store.append(&answer) {
        return refuse(&pending_answer_store_refusal(spec.file(), &e));
    }
    let text = pending_answered_text(&answer);
    if json {
        crate::show_json(&json!({
            "schema": ANSWER_SCHEMA,
            "version": ANSWER_VERSION,
            "file": pending.file().display().to_string(),
            "answer": crate::pending::answer_json(&answer),
            "text": text,
        }));
    } else {
        crate::show(text);
    }
    ExitCode::SUCCESS
}

pub(crate) fn usage(json: bool) -> ExitCode {
    crate::usage_error("answer", json, ANSWER_USAGE)
}
