#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_agent::{AgentCli, events::*};
use shipmaster_core::{AgentRunner, Phase, SessionEnd, Timestamp};
use shipmaster_platform::Cancel;
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
use support::*;
const STREAM: &str = include_str!("fixtures/codex-stream.jsonl");
fn item(c: &Case) -> PathBuf {
    c.root.join("q.toml.orq/events/p1-901")
}
fn events(c: &Case) -> ItemEvents {
    ItemEvents::new(&c.root.join("q.toml.orq"), "p1-901")
}
fn req(c: &Case) -> shipmaster_core::SessionRequest {
    request(
        &role("codex", Some("gpt-6.1-sol"), None),
        Phase::Red,
        &c.project,
        PROMPT,
        30,
    )
}
fn lines(c: &Case, n: usize) -> Vec<Value> {
    let s = fs::read_to_string(item(c).join(format!("{n}-red.jsonl"))).unwrap();
    assert!(s.ends_with('\n'));
    s.lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn custom(c: &Case, stream: &str, extra: &str, code: i32) -> AgentCli {
    let data = c.root.join("stream.data");
    fs::write(&data, stream).unwrap();
    let script = c.fake(
        "codex",
        &Fake {
            stdout: &[],
            message: Some("codex-red-last-message.txt"),
            ..Fake::default()
        },
    );
    let body = fs::read_to_string(&script).unwrap();
    fs::write(
        &script,
        format!(
            "{}\n/bin/cat {}\n{extra}\nexit {code}\n",
            body.strip_suffix("\nexit 0\n").unwrap(),
            quote(&data)
        ),
    )
    .unwrap();
    AgentCli::with_programs(&script, &script).with_environment(&[("PATH", "/usr/bin:/bin")])
}
fn run(c: &Case, stream: &str) -> SessionEnd {
    end(custom(c, stream, "", 0).with_events(events(c)).run(&req(c)))
}
fn stream(rows: &[Value]) -> String {
    rows.iter().map(|v| format!("{v}\n")).collect()
}
#[test]
fn codex_stream_writes_normalized_events_in_order() {
    let c = Case::new("122-normalized");
    run(&c, STREAM);
    let rows = lines(&c, 1);
    let expected = [
        ("session_start", "red session started: codex gpt-6.1-sol"),
        ("message", "I will read the RED brief and item 900."),
        (
            "tool",
            "command: /bin/zsh -lc 'cargo test -p orq-core --test gate_echo'",
        ),
        (
            "tool",
            "command: /bin/zsh -lc 'cargo test -p orq-core --test gate_echo': ok",
        ),
        (
            "tool",
            "file_change: add /work/project/crates/orq-core/tests/gate_echo.rs, update /work/project/crates/orq-core/src/lib.rs",
        ),
        (
            "tool",
            "file_change: add /work/project/crates/orq-core/tests/gate_echo.rs, update /work/project/crates/orq-core/src/lib.rs: ok",
        ),
        ("tool", "command: /bin/zsh -lc 'false"),
        ("tool", "command: /bin/zsh -lc 'false: failed"),
        ("message", "The RED is committed."),
        ("result", "result: completed"),
        ("session_end", "red session ended: ok"),
    ];
    assert_eq!(rows.len(), expected.len());
    for (i, (row, (kind, summary))) in rows.iter().zip(expected).enumerate() {
        assert_eq!(row["seq"], i + 1);
        assert_eq!(row["role"], "red");
        assert_eq!(row["agent"], "codex");
        assert_eq!(row["model"], "gpt-6.1-sol");
        assert_eq!(row["kind"], kind);
        assert_eq!(row["summary"], summary);
        assert_eq!(row["truncated"], false);
        let at = row["at"].as_str().unwrap();
        assert!(Timestamp::parse(at).is_some());
        assert_eq!(at.len(), 24);
        assert!(at.ends_with('Z'));
        let mut keys = vec![
            "agent",
            "at",
            "kind",
            "model",
            "role",
            "seq",
            "summary",
            "truncated",
        ];
        if kind == "message" {
            keys.push("text");
            assert_eq!(row["text"], summary);
        }
        if kind == "session_end" {
            keys.push("result");
            assert_eq!(row["result"], "ok");
        }
        keys.sort();
        assert_eq!(
            row.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            keys
        );
    }
}
#[test]
fn codex_tool_outputs_reasoning_and_unknown_items_never_reach_the_file() {
    let c = Case::new("122-no-bodies");
    run(&c, STREAM);
    end(c
        .runner(&Fake {
            message: Some("codex-red-last-message.txt"),
            ..Fake::default()
        })
        .with_events(events(&c))
        .run(&req(&c)));
    for n in [1, 2] {
        let text = fs::read_to_string(item(&c).join(format!("{n}-red.jsonl"))).unwrap();
        for hidden in [
            "COMMAND-OUTPUT-BODY",
            "FAILED-OUTPUT-BODY",
            "REASONING-BODY",
            "TODO-BODY",
            "SECOND-LINE-BODY",
            "aggregated_output",
            "thread_id",
            "input_tokens",
            "shipcraft: branch gate/004-agents",
            "Compiling orq-core",
        ] {
            assert!(!text.contains(hidden), "leaked {hidden}");
        }
    }
    let rows = lines(&c, 2);
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[13]["summary"], "result: completed");
}
#[test]
fn codex_session_end_is_the_same_with_its_events() {
    for spec in [
        Fake {
            stdout: &["codex-stream.jsonl"],
            message: Some("codex-red-last-message.txt"),
            ..Fake::default()
        },
        Fake {
            message: Some("codex-red-last-message.txt"),
            ..Fake::default()
        },
        Fake {
            stdout: &["codex-unknown-model-events.jsonl"],
            stderr: &["codex-unknown-model-stderr.txt"],
            code: 1,
            ..Fake::default()
        },
        Fake {
            stdout: &[],
            stderr: &["codex-flag-usage-stderr.txt"],
            code: 2,
            ..Fake::default()
        },
    ] {
        let c = Case::new("122-end-control");
        let without = c.runner(&spec).run(&req(&c));
        let with = c.runner(&spec).with_events(events(&c)).run(&req(&c));
        assert_eq!(with, without);
    }
}
#[test]
fn a_failed_codex_turn_and_its_errors_become_events() {
    let c = Case::new("122-failed");
    let got = end(c
        .runner(&Fake {
            stdout: &["codex-unknown-model-events.jsonl"],
            stderr: &["codex-unknown-model-stderr.txt"],
            code: 1,
            ..Fake::default()
        })
        .with_events(events(&c))
        .run(&req(&c)));
    assert!(got.error().is_some());
    let rows = lines(&c, 1);
    assert_eq!(rows.len(), 5);
    for (row, message) in rows[1..3].iter().zip([
        "Model metadata for `no-such-model-x` not found. Defaulting to fallback metadata; this can degrade performance and cause issues.",
        "The 'no-such-model-x' model is not supported when using Codex with a ChatGPT account.",
    ]) { assert_eq!(row["kind"], "message"); assert_eq!(row["summary"], format!("error: {message}")); assert_eq!(row["text"], row["summary"]); }
    assert_eq!(rows[3]["kind"], "result");
    assert_eq!(rows[3]["summary"], "result: failed");
    assert_eq!(
        rows[3]["text"],
        "The 'no-such-model-x' model is not supported when using Codex with a ChatGPT account."
    );
    assert_eq!(rows[4]["kind"], "session_end");
    assert_eq!(rows[4]["summary"], "red session ended: failed");
    assert_eq!(rows[4]["result"], "failed");
}
#[test]
fn codex_tool_summaries_are_masked_and_cut_and_keep_their_outcome() {
    let c = Case::new("122-cut");
    let command = "/bin/zsh -lc 'echo OPENAI_API_KEY=abc123xyz'";
    run(
        &c,
        &stream(&[
            json!({"type":"item.started","item":{"type":"command_execution","command":command}}),
            json!({"type":"item.completed","item":{"type":"command_execution","command":command,"status":"completed","exit_code":0,"aggregated_output":"OUTPUT-OF-THE-COMMAND abc123xyz"}}),
            json!({"type":"item.completed","item":{"type":"command_execution","command":format!("echo {}", "a".repeat(400)),"status":"failed","exit_code":2}}),
            json!({"type":"turn.completed"}),
        ]),
    );
    let rows = lines(&c, 1);
    assert_eq!(rows.len(), 6);
    assert_eq!(
        rows[1]["summary"],
        "command: /bin/zsh -lc 'echo OPENAI_API_KEY=[masked]'"
    );
    assert_eq!(
        rows[2]["summary"],
        "command: /bin/zsh -lc 'echo OPENAI_API_KEY=[masked]': ok"
    );
    let long = rows[3]["summary"].as_str().unwrap();
    assert_eq!(long.chars().count(), SUMMARY_CHARS);
    assert!(long.starts_with("command: echo aaa"));
    assert!(long.ends_with("aaa: failed"));
    assert_eq!(rows[3]["truncated"], true);
    assert_eq!(rows[4]["summary"], "result: completed");
    let all = fs::read_to_string(item(&c).join("1-red.jsonl")).unwrap();
    assert!(!all.contains("abc123xyz"));
    assert!(!all.contains("OUTPUT-OF-THE-COMMAND"));
}
#[test]
fn unknown_codex_events_and_items_are_dropped() {
    let c = Case::new("122-unknown");
    run(
        &c,
        &stream(&[
            json!({"type":"session.configured"}),
            json!({"type":"item.started","item":{"type":"agent_message","text":"not complete"}}),
            json!({"type":"item.updated","item":{"type":"agent_message","text":"not complete"}}),
            json!({"type":"item.completed","item":{"type":"web_search","text":"ignored"}}),
            json!({"type":"item.completed","item":{"type":"mcp_tool_call","text":"ignored"}}),
            json!({"type":"item.completed","item":{"type":"agent_message","text":" \n\t"}}),
            json!({"type":"item.completed","item":"not an object"}),
            json!({"type":42}),
            json!({"type":"turn.completed"}),
        ]),
    );
    let rows = lines(&c, 1);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["kind"], "session_start");
    assert_eq!(rows[1]["kind"], "result");
    assert_eq!(rows[1]["summary"], "result: completed");
    assert_eq!(rows[2]["kind"], "session_end");
    assert_eq!(rows[2]["result"], "ok");
}
#[test]
fn codex_events_are_written_while_the_session_runs() {
    let c = Case::new("122-live");
    let extra = format!(
        "i=0; while [ ! -f \"$rec/go\" ]; do i=$((i+1)); [ \"$i\" -lt 600 ] || exit 97; /bin/sleep 0.05; done\n/bin/cat {}",
        quote(&fixture("codex-stream-tail.jsonl"))
    );
    let runner = Arc::new(
        custom(
            &c,
            include_str!("fixtures/codex-stream-head.jsonl"),
            &extra,
            0,
        )
        .with_events(events(&c))
        .with_cancel(Cancel::new()),
    );
    let request = req(&c);
    let worker = Arc::clone(&runner);
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let _ = tx.send(worker.run(&request));
    });
    let until = Instant::now() + Duration::from_secs(10);
    let mut live = false;
    while Instant::now() < until {
        live = fs::read_to_string(item(&c).join("1-red.jsonl")).is_ok_and(|s| {
            s.lines()
                .any(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == "message"))
        });
        if live {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let before = fs::read_to_string(item(&c).join("1-red.jsonl")).unwrap_or_default();
    let pending = matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
    fs::write(c.rec.join("go"), "go").unwrap();
    if !live {
        runner.stop_session();
    }
    let result = rx.recv_timeout(Duration::from_secs(10));
    handle.join().unwrap();
    assert!(live, "no message event while codex ran");
    assert!(pending);
    assert!(
        !before
            .lines()
            .any(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == "session_end"))
    );
    assert_eq!(end(result.unwrap()).error(), None);
    let rows = lines(&c, 1);
    assert_eq!(rows.last().unwrap()["kind"], "session_end");
    assert_eq!(rows.last().unwrap()["result"], "ok");
}
