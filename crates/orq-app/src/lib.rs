//! `orq-app`: ADR-012's application layer, what every entry point shares. Today it builds
//! the `orq-status`, `orq-pending`, `orq-error` and `orq-answer` documents and holds the
//! pending evidence reader (item 080), and checks the safety rules of `orq run`, `orq queue`
//! and `orq answer` (`rules`, item 093); items 094 and 095 add the use cases and the port
//! wiring. It never reads argv, prints or exits.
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
pub mod read;
pub use evidence::EvidenceFiles;

pub mod rules;
