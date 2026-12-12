//! ADR-012's application layer: the shared JSON documents and pending evidence reader.
//! Items 093 to 095 add the use cases, wiring and safety rules. This layer never reads
//! argv, prints or exits.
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

pub mod json;
