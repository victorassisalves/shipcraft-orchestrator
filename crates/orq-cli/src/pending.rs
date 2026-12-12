//! `orq pending <file> [--json]` (item 053): what in a queue file waits for a person, with
//! the evidence a decision needs. It reads what `orq status` reads, writes nothing and never
//! fetches.

use orq_adapter_item_files::QueueFile;
use orq_core::{QueueSource, pending_view};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const PENDING_USAGE: &str = "orq: usage: orq pending <file> [--json]";

pub(crate) fn pending(args: &[String]) -> ExitCode {
    let json = args.iter().any(|arg| arg == "--json");
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--json" {
            continue;
        } else if arg.starts_with('-') {
            return usage(json);
        } else {
            positional.push(arg.as_str());
        }
    }
    let [file] = positional[..] else {
        return usage(json);
    };
    let spec = match QueueFile::new().read(Path::new(file)) {
        Ok(spec) => spec,
        Err(refused) => return crate::refuse("pending", json, refused.refusal()),
    };
    let view = crate::queue_view(&spec);
    let program = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .unwrap_or_else(|_| PathBuf::from("orq"));
    let pending = pending_view(&spec, &view, &orq_app::EvidenceFiles, &program);
    let text = if json {
        serde_json::to_string_pretty(&orq_app::json::pending_document(&pending)).unwrap_or_default()
    } else {
        pending.to_string()
    };
    let mut stdout = std::io::stdout().lock();
    // A closed pipe (`orq pending | head`) is not an error of the view.
    let _ = writeln!(stdout, "{text}");
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

pub(crate) fn usage(json: bool) -> ExitCode {
    crate::usage_error("pending", json, PENDING_USAGE)
}
