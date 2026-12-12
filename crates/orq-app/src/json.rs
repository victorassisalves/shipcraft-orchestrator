//! The v1 documents shared by the entry points (item 080).
use orq_core::{PendingAnswer, PendingView, QueueSpec, Refusal, StatusView};
use serde_json::Value;

pub fn refusal_document(_command: &str, _refusal: &Refusal) -> Value {
    Value::Null
}

pub fn usage_document(_command: &str, _line: &str) -> Value {
    Value::Null
}

pub fn status_document(_spec: &QueueSpec, _view: &StatusView) -> Value {
    Value::Null
}

pub fn pending_document(_view: &PendingView) -> Value {
    Value::Null
}

pub fn answer_document(_view: &PendingView, _answer: &PendingAnswer, _text: &str) -> Value {
    Value::Null
}
