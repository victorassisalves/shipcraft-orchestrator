#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_core::Tokens;
use support::*;
#[test] // AC 17
fn session_id_uses_first_nonempty_thread_or_claude_result_even_on_error() {
    for (agent, sample, want, code) in [
        (
            "codex",
            "codex-red-events.jsonl",
            Some("00000000-0000-0000-0000-000000000000"),
            0,
        ),
        (
            "codex",
            "codex-thread-ids.jsonl",
            Some("11111111-1111-1111-1111-111111111111"),
            0,
        ),
        (
            "codex",
            "codex-thread-empty.jsonl",
            Some("33333333-3333-3333-3333-333333333333"),
            0,
        ),
        ("codex", "codex-boundary-events.jsonl", None, 0),
        (
            "claude",
            "claude-green-result.json",
            Some("00000000-0000-0000-0000-000000000000"),
            0,
        ),
        (
            "claude",
            "claude-unknown-model-result.json",
            Some("00000000-0000-0000-0000-000000000000"),
            1,
        ),
        ("claude", "claude-minimal-result.json", None, 0),
    ] {
        let c = Case::new(sample);
        let got = c.run(
            agent,
            &Fake {
                stdout: &[sample],
                code,
                ..Fake::default()
            },
        );
        assert_eq!(got.session_id(), want, "{sample}");
        assert_eq!(got.exit_code(), Some(code), "{sample}");
        if sample == "codex-thread-ids.jsonl" {
            assert_eq!(got.tokens(), Tokens::new(1, 0, 0, 1, 0));
            assert_eq!(got.error(), None);
        }
        if code == 1 {
            let v: serde_json::Value =
                serde_json::from_str(include_str!("fixtures/claude-unknown-model-result.json"))
                    .unwrap();
            assert_eq!(got.error(), v["result"].as_str());
        }
    }
}
