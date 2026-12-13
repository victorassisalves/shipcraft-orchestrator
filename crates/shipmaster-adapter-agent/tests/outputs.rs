#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_core::{AgentRunner, Tokens};
use std::fs;
use support::*;
const CODEX_TOKENS: [u64; 5] = [181037, 154368, 0, 868, 143];
#[test] // AC 14: both pipes exceed a pipe buffer and must be drained concurrently.
fn codex_live_large_pipes_return_message_and_last_turn_usage() {
    let case = Case::new("large-pipes");
    let spec = Fake {
        stdout: &["codex-red-events.jsonl", "codex-red-events.jsonl"],
        stderr: &["codex-red-events.jsonl", "codex-red-events.jsonl"],
        message: Some("codex-red-last-message.txt"),
        ..Fake::default()
    };
    let result = case.runner(&spec).run(&request(
        &role("codex", None, None),
        shipmaster_core::Phase::Red,
        &case.project,
        PROMPT,
        30,
    ));
    let got = end(result);
    assert_eq!(got.exit_code(), Some(0));
    assert!(!got.timed_out());
    assert_eq!(
        got.final_message(),
        Some(include_str!("fixtures/codex-red-last-message.txt"))
    );
    assert_eq!(got.error(), None);
    assert_eq!(counts(&got), CODEX_TOKENS);
    assert_eq!(got.cost_usd(), None);
    // Last completed usage wins, invalid unsigned counts become zero, unknown objects and
    // nonobjects do not replace it. A later completed event clears a prior failed event.
    for stdout in [
        vec![
            "codex-unknown-model-events.jsonl",
            "codex-boundary-events.jsonl",
        ],
        vec!["codex-red-events.jsonl", "codex-boundary-events.jsonl"],
    ] {
        let case = Case::new("last-turn");
        let got = case.run(
            "codex",
            &Fake {
                stdout: &stdout,
                ..Fake::default()
            },
        );
        assert_eq!(counts(&got), [0, 0, 7, 0, 0]);
        assert_eq!(got.error(), None);
        assert_eq!(got.cost_usd(), None);
    }
}
#[test] // AC 15a
fn codex_live_failure_keeps_turn_error_without_stderr_suffix() {
    let case = Case::new("codex-failure");
    let got = case.run(
        "codex",
        &Fake {
            stdout: &["codex-unknown-model-events.jsonl"],
            stderr: &["codex-unknown-model-stderr.txt"],
            code: 1,
            ..Fake::default()
        },
    );
    assert_eq!(got.exit_code(), Some(1));
    assert!(!got.timed_out());
    assert_eq!(
        got.error(),
        Some(
            "The 'no-such-model-x' model is not supported when using Codex with a ChatGPT account."
        )
    );
    assert_eq!(got.final_message(), None);
    assert_eq!(counts(&got), [0; 5]);
    assert_eq!(got.cost_usd(), None);
    let case = Case::new("completed-then-failed");
    let got = case.run(
        "codex",
        &Fake {
            stdout: &["codex-red-events.jsonl", "codex-unknown-model-events.jsonl"],
            ..Fake::default()
        },
    );
    assert!(got.error().unwrap().contains("no-such-model-x"));
    assert_eq!(counts(&got), CODEX_TOKENS);
}
#[test] // AC 15b
fn codex_missing_failure_message_and_own_signal_are_not_timeout() {
    for sample in [
        "codex-failed-no-message.jsonl",
        "codex-failed-empty.jsonl",
        "codex-failed-nonstring.jsonl",
    ] {
        let case = Case::new("codex-signal");
        let got = case.run(
            "codex",
            &Fake {
                stdout: &[sample],
                extra: "/bin/kill -s KILL $$",
                ..Fake::default()
            },
        );
        assert_eq!(got.exit_code(), None);
        assert!(!got.timed_out());
        assert_eq!(
            got.error(),
            Some("codex reported turn.failed with no message")
        );
        assert_eq!(got.final_message(), None);
        assert_eq!(counts(&got), [0; 5]);
    }
}
#[test] // AC 16a
fn codex_missing_blank_and_lossy_message_files_preserve_usage() {
    for message in [None, Some("blank-line.txt")] {
        let case = Case::new("no-message");
        let got = case.run(
            "codex",
            &Fake {
                message,
                ..Fake::default()
            },
        );
        assert_eq!(got.final_message(), None);
        assert_eq!(counts(&got), CODEX_TOKENS);
        assert_eq!(got.error(), None);
    }
    let case = Case::new("lossy-message");
    let got = case.run(
        "codex",
        &Fake {
            message: Some("lossy.txt"),
            ..Fake::default()
        },
    );
    assert_eq!(got.final_message(), Some("lead \u{fffd}"));
}
#[test] // AC 16b
fn codex_unreadable_output_alone_gets_last_nonblank_stderr_line() {
    for stderr in [
        vec![],
        vec!["codex-unknown-model-stderr.txt", "blank-line.txt"],
    ] {
        let case = Case::new("unreadable-codex");
        let got = case.run(
            "codex",
            &Fake {
                stdout: &["codex-timeout-events.jsonl"],
                stderr: &stderr,
                ..Fake::default()
            },
        );
        let error = got.error().expect("unreadable output error");
        assert!(error.starts_with("codex output cannot be read: "));
        if stderr.is_empty() {
            assert!(!error.contains("; stderr:"));
        } else {
            assert!(error.ends_with("; stderr: Reading additional input from stdin..."));
        }
        assert_eq!(got.exit_code(), Some(0));
        assert!(!got.timed_out());
        assert_eq!(counts(&got), [0; 5]);
    }
}
#[test] // AC 17
fn claude_live_result_keeps_reported_tokens_message_and_cost() {
    let case = Case::new("claude-success");
    let got = case.run(
        "claude",
        &Fake {
            stdout: &["claude-green-result.json"],
            ..Fake::default()
        },
    );
    assert_eq!(got.exit_code(), Some(0));
    assert!(!got.timed_out());
    assert!(
        got.final_message()
            .unwrap()
            .starts_with("The GREEN for item 900 is committed, and its lock is closed.")
    );
    assert_eq!(got.error(), None);
    assert_eq!(counts(&got), [10, 309274, 62569, 1010, 59]);
    assert_eq!(got.cost_usd(), Some(0.5826468));
    let case = Case::new("claude-boundary-usage");
    let got = case.run(
        "claude",
        &Fake {
            stdout: &["claude-boundary-result.json"],
            ..Fake::default()
        },
    );
    assert_eq!(counts(&got), [0, 0, 7, 0, 0]);
    assert_eq!(got.cost_usd(), None);
    assert_eq!(got.final_message(), Some("  done"));
    assert_eq!(got.error(), None);
    let case = Case::new("claude-no-usage");
    let got = case.run(
        "claude",
        &Fake {
            stdout: &["claude-minimal-result.json"],
            ..Fake::default()
        },
    );
    assert_eq!(got.tokens(), Tokens::default());
    assert_eq!(got.cost_usd(), None);
}
#[test] // AC 18a
fn claude_live_and_missing_error_results_never_become_final_messages() {
    let case = Case::new("claude-failure");
    let got = case.run(
        "claude",
        &Fake {
            stdout: &["claude-unknown-model-result.json"],
            stderr: &["claude-unknown-model-stderr.txt"],
            code: 1,
            ..Fake::default()
        },
    );
    let live: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/claude-unknown-model-result.json")).unwrap();
    assert_eq!(got.exit_code(), Some(1));
    assert!(!got.timed_out());
    assert_eq!(got.error(), live["result"].as_str());
    assert_eq!(got.final_message(), None);
    assert_eq!(counts(&got), [0; 5]);
    assert_eq!(got.cost_usd(), Some(0.0));
    for sample in [
        "claude-error-missing.json",
        "claude-error-blank.json",
        "claude-error-nonstring.json",
    ] {
        let case = Case::new("claude-fallback");
        let got = case.run(
            "claude",
            &Fake {
                stdout: &[sample],
                ..Fake::default()
            },
        );
        assert_eq!(got.error(), Some("claude reported is_error with no result"));
        assert_eq!(got.final_message(), None);
    }
}
#[test] // AC 18b
fn claude_unreadable_output_requires_one_result_object_and_suffixes_stderr() {
    for sample in [
        "empty.txt",
        "not-result.json",
        "two-results.json",
        "lossy.txt",
    ] {
        let case = Case::new("unreadable-claude");
        let got = case.run(
            "claude",
            &Fake {
                stdout: &[sample],
                stderr: &["claude-unknown-model-stderr.txt", "blank-line.txt"],
                code: 1,
                ..Fake::default()
            },
        );
        assert_eq!(got.exit_code(), Some(1));
        assert!(!got.timed_out());
        let error = got.error().expect("unreadable output error");
        assert!(error.starts_with("claude output cannot be read: "));
        assert!(error.ends_with("; stderr: [claude-code:unrecognized_model] {\"model\":\"no-such-model-x\",\"query_source\":\"sdk\"}"));
        assert_eq!(got.final_message(), None);
        assert_eq!(counts(&got), [0; 5]);
    }
    // A valid JSON string can contain the replacement character after lossy decoding.
    assert!(fs::read(fixture("lossy.txt")).unwrap().contains(&255));
}
