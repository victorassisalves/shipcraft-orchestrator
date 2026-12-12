//! `orq-app`: ADR-012's application layer, what every entry point shares. Today it builds
//! the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents and holds the
//! pending evidence reader (item 080), checks the safety rules of `orq run`, `orq queue`
//! and `orq answer` (`rules`, item 093), and holds the read use cases `status`, `pending`,
//! `answer` and `report` with their wiring (`read`) and the `orq-report` document (item
//! 094), and the `run` use case with its run state and run handle (`run`, item 095); item
//! 097 adds the `queue` use case. It never reads argv, prints or exits.
#![forbid(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    reason = "the application layer returns values; only an entry point writes (ADR-012)"
)]
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]

mod evidence;
pub mod json;
pub mod queue;
pub mod read;

pub mod rules;
pub mod run;

pub use orq_core::{
    PendingChoice, QueueStop, Refusal, RefusalCode, RunEvent, merge_wait_minutes, refusal_arg,
};
