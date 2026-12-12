//! `orq answer <file> <id> retry|hold` (item 069): a person answers one entry that
//! `orq pending <file>` lists. The answer is one line appended to `<file>.orq/answers.jsonl`
//! under an exclusive lock; an agent session never answers.

use orq_adapter_agent::SESSION_MARKER;
use orq_adapter_item_files::QueueFile;
use orq_adapter_journal::AnswerFiles;
use orq_core::{
    PendingAnswerStore, PendingChoice, QueueSource, WallClock, pending_answer,
    pending_answer_session_refusal, pending_answer_store_refusal, pending_answered_text,
    pending_view,
};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ANSWER_USAGE: &str = "orq: usage: orq answer <file> <id> retry|hold";

pub(crate) fn answer(args: &[String]) -> ExitCode {
    let [file, id, choice] = args else {
        return usage();
    };
    if args.iter().any(|arg| arg.starts_with('-')) {
        return usage();
    }
    let Some(choice) = PendingChoice::parse(choice) else {
        return usage();
    };
    if std::env::var_os(SESSION_MARKER).is_some() {
        crate::say(pending_answer_session_refusal(SESSION_MARKER));
        return ExitCode::from(1);
    }
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => {
            crate::say(refused.refusal());
            return ExitCode::from(1);
        }
    };
    let store = AnswerFiles::new(&spec.folder());
    if let Err(e) = store.answers() {
        crate::say(pending_answer_store_refusal(spec.file(), &e));
        return ExitCode::from(1);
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
        Err(refusal) => {
            crate::say(refusal);
            return ExitCode::from(1);
        }
    };
    if let Err(e) = store.append(&answer) {
        crate::say(pending_answer_store_refusal(spec.file(), &e));
        return ExitCode::from(1);
    }
    crate::show(pending_answered_text(&answer));
    ExitCode::SUCCESS
}

pub(crate) fn usage() -> ExitCode {
    crate::say(ANSWER_USAGE);
    ExitCode::from(2)
}
