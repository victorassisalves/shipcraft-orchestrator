//! `orq answer <file> <id> retry|hold [--json]` (items 069 and 082): a person answers one entry that
//! `orq pending <file>` lists. The answer is one line appended to `<file>.orq/answers.jsonl`
//! under an exclusive lock; an agent session never answers.

use shipmaster_app::PendingChoice;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ANSWER_USAGE: &str = "shipmaster: usage: shipmaster answer <file> <id> retry|hold [--json]";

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
    let program = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .unwrap_or_else(|_| PathBuf::from("shipmaster"));
    let env = shipmaster_app::rules::Environment::read();
    let answered = match shipmaster_app::read::answer(Path::new(file), id, choice, &program, &env) {
        Ok(answered) => answered,
        Err(refusal) => return crate::refuse("answer", json, &refusal),
    };
    if json {
        crate::show_json(&shipmaster_app::json::answer_document(
            &answered.view,
            &answered.answer,
            &answered.text,
        ));
    } else {
        crate::show(answered.text);
    }
    ExitCode::SUCCESS
}

pub(crate) fn usage(json: bool) -> ExitCode {
    crate::usage_error("answer", json, ANSWER_USAGE)
}
