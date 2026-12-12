//! The v1 documents shared by the entry points (item 080). Each function returns the
//! document as a `serde_json::Value` and prints nothing.
use orq_core::{
    Areas, ItemHolder, ItemStatus, JournalRow, PendingAnswer, PendingChoice, PendingEntry,
    PendingView, Phase, QueueSpec, Refusal, SlotKind, SlotState, StatusView,
};
use serde_json::{Map, Value, json};
use std::path::Path;

/// The `orq-report` document (items 019, 041 and 054).
pub fn report_document(_numbers: &orq_core::Numbers) -> Value {
    Value::Null
}

/// The `orq-error` document of `refusal`, refused by `command` (item 082).
pub fn refusal_document(command: &str, refusal: &Refusal) -> Value {
    let args: Map<String, Value> = refusal
        .args()
        .iter()
        .map(|(key, value)| ((*key).to_owned(), json!(value)))
        .collect();
    error_json(
        command,
        refusal.code(),
        refusal.by(),
        refusal.what(),
        (refusal.why(), refusal.next()),
        refusal.text(),
        args,
    )
}

/// The `orq-error` document with code `usage` for the usage `line` of `command` (item 082).
pub fn usage_document(command: &str, line: &str) -> Value {
    let what = line.strip_prefix("orq: usage: ").unwrap_or(line);
    error_json(
        command,
        orq_core::refusal_code::USAGE,
        "orq",
        what,
        ("", ""),
        line,
        Map::new(),
    )
}

/// The `orq-answer` document: `answer`, written for `view`'s queue file, and its `text` (item 082).
pub fn answer_document(view: &PendingView, answer: &PendingAnswer, text: &str) -> Value {
    json!({
        "schema": orq_core::ANSWER_SCHEMA,
        "version": orq_core::ANSWER_VERSION,
        "file": view.file().display().to_string(),
        "answer": answer_json(answer),
        "text": text,
    })
}

/// Item 082: the `orq-error` document, version 1.
fn error_json(
    command: &str,
    code: &str,
    by: &str,
    what: &str,
    (why, next): (&str, &str),
    text: &str,
    args: Map<String, Value>,
) -> Value {
    json!({
        "schema": orq_core::ERROR_SCHEMA,
        "version": orq_core::ERROR_VERSION,
        "command": command,
        "code": code,
        "by": by,
        "what": what,
        "why": why,
        "next": next,
        "text": text,
        "lines": text.split('\n').collect::<Vec<_>>(),
        "args": args,
    })
}

/// `*` when whole, else the names joined by `,` (the view's text).
fn areas_json(areas: &Areas) -> String {
    if areas.is_whole() {
        "*".into()
    } else {
        areas.names().join(",")
    }
}

fn row_json(row: &JournalRow) -> Value {
    match row {
        JournalRow::Start(start) => json!({
            "kind": "start",
            "phase": start.key().phase().name(),
            "attempt": start.key().attempt(),
            "at": start.at().to_string(),
            "result": Value::Null,
        }),
        JournalRow::End(end) => json!({
            "kind": "end",
            "phase": end.key().phase().name(),
            "attempt": end.key().attempt(),
            "at": end.at().to_string(),
            "result": end.result().name(),
        }),
        _ => Value::Null,
    }
}

fn item_status_json(folder: &Path, project: &str, item: &ItemStatus) -> Value {
    let item_lock = item.item_lock().map(|state| {
        let path = folder
            .join("items")
            .join(format!("{project}-{}.lock", item.id()));
        let holder = state.holder();
        json!({
            "path": path.display().to_string(),
            "held": state.held(),
            "pid": holder.map(ItemHolder::pid),
            "since": holder.map(|h| h.since().to_string()),
            "areas": holder.map(|h| areas_json(h.areas())),
        })
    });
    let run_lock = item.run_lock().map(|h| {
        json!({
            "path": h.path(),
            "pid": h.pid(),
            "item": h.item(),
            "since": h.since().map(|since| since.to_string()),
        })
    });
    json!({
        "id": item.id(),
        "areas": areas_json(item.areas()),
        "held_areas": item.held_areas().map(areas_json),
        "item_file_error": item.item_file_error(),
        "worktree": item.worktree().map(|p| p.display().to_string()),
        "old_layout": item.old_layout(),
        "branches": item.branches(),
        "item_lock": item_lock,
        "item_lock_error": item.item_lock_error(),
        "run_lock": run_lock,
        "run_lock_error": item.run_lock_error(),
        "last_row": item.rows().last().map_or(Value::Null, row_json),
        "card": {
            "complete": item.card().complete(),
            "criteria": item.card().criteria(),
            "gaps": item.card().gaps().iter().map(|gap| gap.name()).collect::<Vec<_>>(),
            "text": item.card().text(),
        },
    })
}

fn slot_json(index: usize, slot: &SlotState) -> Value {
    json!({
        "index": index + 1,
        "state": slot.name(),
        "pid": slot.pid(),
        "alive": slot.alive(),
        "session_dir": slot.session_dir(),
        "detail": slot.detail(),
        "path": slot.path().map(|p| p.display().to_string()),
    })
}

/// The `orq-status` document (item 028).
pub fn status_document(spec: &QueueSpec, view: &StatusView) -> Value {
    let folder = spec.folder();
    let limits = view.limits();
    let projects: Vec<Value> = view
        .projects()
        .iter()
        .map(|project| {
            let name = project.name();
            let in_progress: Vec<&str> = view
                .in_progress()
                .iter()
                .filter(|(p, _)| p == name)
                .map(|(_, id)| id.as_str())
                .collect();
            json!({
                "name": name,
                "path": project.path().display().to_string(),
                "problem": project.problem(),
                "card_gate": project.card_gate(),
                "stale_base": match (project.base_state(), project.base_error()) {
                    (Some(state), _) => state.name(),
                    (None, Some(_)) => "unknown",
                    (None, None) => "not_checked",
                },
                "stale_base_behind": match project.base_state() {
                    Some(orq_core::BaseState::Current) => Some(0),
                    Some(orq_core::BaseState::Behind(n)) => Some(n),
                    _ => None,
                },
                "stale_base_detail": match (project.base_state(), project.base_error()) {
                    (Some(state), _) => state.detail().map(str::to_owned),
                    (None, error) => error.map(str::to_owned),
                },
                "wip": {"used": view.project_wip_used(name), "allowed": project.wip()},
                "in_progress": in_progress,
                "items": project
                    .items()
                    .iter()
                    .map(|item| item_status_json(&folder, name, item))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    let slots = |kind: SlotKind| -> Vec<Value> {
        view.slots(kind)
            .iter()
            .enumerate()
            .map(|(index, slot)| slot_json(index, slot))
            .collect()
    };
    let entries: Vec<Value> = view
        .entries()
        .iter()
        .map(|entry| {
            json!({
                "list": entry.list(),
                "project": entry.entry().project(),
                "item": entry.entry().item(),
                "state": entry.word(),
                "start": entry.start(),
                "reason": entry.reason(),
                "phase": entry.phase().map(Phase::name),
                "holder": entry.holder(),
                "area": entry.area(),
                "text": entry.text(),
                "answer": entry.answer().map(PendingChoice::name),
            })
        })
        .collect();
    json!({
        "schema": orq_core::STATUS_SCHEMA,
        "version": orq_core::STATUS_VERSION,
        "file": view.file().display().to_string(),
        "limits": {
            "wip": {"used": view.wip_used(), "allowed": limits.wip()},
            "sessions": {"used": view.slots_used(SlotKind::Session), "allowed": limits.sessions()},
            "runners": {"used": view.slots_used(SlotKind::Runner), "allowed": limits.runners()},
        },
        "projects": projects,
        "slots": {"sessions": slots(SlotKind::Session), "runners": slots(SlotKind::Runner)},
        "entries": entries,
        "item_locks_error": view.item_locks_error(),
    })
}

fn path_json(path: Option<&Path>) -> Value {
    path.map_or(Value::Null, |path| json!(path.display().to_string()))
}

fn entry_json(entry: &PendingEntry) -> Value {
    json!({
        "id": entry.id(),
        "project": entry.project(),
        "item": entry.item(),
        "list": entry.list(),
        "reason": entry.reason(),
        "phase": entry.phase().map(Phase::name),
        "attempt": entry.attempt(),
        "why": entry.why(),
        "action": entry.action(),
        "next": entry.next(),
        "command": entry.command().map_or(Value::Null, |command| json!({
            "argv": command.argv(),
            "text": command.text(),
        })),
        "wrong_test": entry.wrong_test(),
        "branches": entry.branches(),
        "evidence": {
            "item_file": path_json(entry.item_file()),
            "journal": path_json(entry.journal()),
            "log": path_json(entry.log()),
            "worktree": path_json(entry.worktree()),
            "wrong_test_report": path_json(entry.wrong_test_report()),
        },
        "pr": entry.pr().map_or(Value::Null, |(number, url)| json!({
            "number": number,
            "url": url,
        })),
        "refusal": entry.refusal(),
        "decisions": entry.decisions().iter().map(|decision| json!({
            "label": decision.label(),
            "text": decision.text(),
        })).collect::<Vec<_>>(),
        "answer": entry.answer().map_or(Value::Null, answer_json),
        "held": entry.held(),
        "answers": entry
            .answer_choices()
            .into_iter()
            .map(PendingChoice::name)
            .collect::<Vec<_>>(),
    })
}

/// The `answer` object of an entry, and of the `orq-answer` document (item 082).
fn answer_json(answer: &PendingAnswer) -> Value {
    json!({
        "id": answer.id(),
        "choice": answer.choice().name(),
        "at_row": answer.at_row().map(|at| at.to_string()),
        "at": answer.at().to_string(),
    })
}

/// The `orq-pending` document (item 053).
pub fn pending_document(view: &PendingView) -> Value {
    json!({
        "schema": orq_core::PENDING_SCHEMA,
        "version": orq_core::PENDING_VERSION,
        "file": view.file().display().to_string(),
        "count": view.entries().len(),
        "held": view.entries().iter().filter(|entry| entry.held()).count(),
        "entries": view.entries().iter().map(entry_json).collect::<Vec<_>>(),
    })
}
