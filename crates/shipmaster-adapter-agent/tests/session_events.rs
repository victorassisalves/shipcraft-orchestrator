#![cfg(unix)]
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_agent::{AgentCli, DraftCli, events::*};
use shipmaster_core::{AgentRunner, DraftRunner, Phase, SessionEnd, Timestamp, ToolError};
use shipmaster_platform::Cancel;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

const STREAM: &str = include_str!("fixtures/claude-stream.jsonl");
fn folder(c: &Case) -> PathBuf {
    c.root.join("q.toml.orq")
}
fn item(c: &Case) -> PathBuf {
    folder(c).join("events/p1-901")
}
fn events(c: &Case) -> ItemEvents {
    ItemEvents::new(&folder(c), "p1-901")
}
fn names(path: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(path)
        .expect("events folder exists")
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}
fn lines(path: &Path) -> Vec<Value> {
    let bytes = fs::read_to_string(path).expect("session events file exists");
    assert!(bytes.ends_with('\n'), "complete JSON lines");
    bytes
        .lines()
        .map(|s| serde_json::from_str(s).expect("normalized JSON event"))
        .collect()
}
fn red_lines(c: &Case) -> Vec<Value> {
    lines(&item(c).join("1-red.jsonl"))
}
fn req(c: &Case, agent: &str, phase: Phase, seconds: u64) -> shipmaster_core::SessionRequest {
    request(
        &role(agent, Some("claude-opus-5-5"), None),
        phase,
        &c.project,
        PROMPT,
        seconds,
    )
}
fn run(c: &Case, phase: Phase) -> SessionEnd {
    end(c
        .runner(&Fake {
            stdout: &["claude-stream.jsonl"],
            ..Fake::default()
        })
        .with_events(events(c))
        .run(&req(c, "claude", phase, 30)))
}
// Dynamic stream content is data, never interpolated into executable shell text.
fn custom(c: &Case, stream: &str, extra: &str, code: i32) -> AgentCli {
    let data = c.root.join("stream.data");
    fs::write(&data, stream).unwrap();
    let script = c.fake(
        "claude",
        &Fake {
            stdout: &[],
            ..Fake::default()
        },
    );
    let mut body = fs::read_to_string(&script).unwrap();
    body = body.strip_suffix("\nexit 0\n").unwrap().to_owned();
    body.push_str(&format!(
        "\n/bin/cat {}\n{extra}\nexit {code}\n",
        quote(&data)
    ));
    fs::write(&script, body).unwrap();
    AgentCli::with_programs(&script, &script).with_environment(&[("PATH", "/usr/bin:/bin")])
}
fn assistant(blocks: Value) -> String {
    format!(
        "{}\n",
        json!({"type":"assistant", "message":{"content":blocks}})
    )
}
fn large_stream() -> String {
    let message = assistant(json!([{"type":"text", "text":"x".repeat(1900)}]));
    format!(
        "{}{}",
        message.repeat(1500),
        include_str!("fixtures/claude-stream-tail.jsonl")
    )
}
fn assert_end(v: &Value, outcome: &str) {
    assert_eq!(v["kind"], "session_end");
    assert_eq!(v["result"], outcome);
}

#[test]
fn claude_stream_writes_normalized_events_in_order() {
    let c = Case::new("116-normalized");
    run(&c, Phase::Red);
    assert_eq!(names(&folder(&c).join("events")), ["p1-901"]);
    assert_eq!(names(&item(&c)), ["1-red.jsonl"]);
    let rows = red_lines(&c);
    let expected = [
        (
            "session_start",
            "red session started: claude claude-opus-5-5",
        ),
        ("message", "I will read the RED brief and item 900."),
        ("tool", "Bash: cargo test -p orq-core --test gate_echo"),
        ("tool", "Bash: cargo test -p orq-core --test gate_echo: ok"),
        (
            "tool",
            "Write: /work/project/crates/orq-core/tests/gate_echo.rs",
        ),
        (
            "tool",
            "Write: /work/project/crates/orq-core/tests/gate_echo.rs: failed",
        ),
        ("result", "result: success"),
        ("session_end", "red session ended: ok"),
    ];
    assert_eq!(rows.len(), expected.len());
    for (i, (v, (kind, summary))) in rows.iter().zip(expected).enumerate() {
        assert_eq!(v["seq"], i + 1);
        assert_eq!(v["role"], "red");
        assert_eq!(v["agent"], "claude");
        assert_eq!(v["model"], "claude-opus-5-5");
        assert_eq!(v["kind"], kind);
        assert_eq!(v["summary"], summary);
        assert_eq!(v["truncated"], false);
        let at = v["at"].as_str().unwrap();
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
        if kind == "message" || kind == "result" {
            keys.push("text");
        }
        if kind == "session_end" {
            keys.push("result");
        }
        keys.sort();
        assert_eq!(
            v.as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            keys
        );
    }
    assert_eq!(rows[1]["text"], expected[1].1);
    assert_eq!(rows[6]["text"], "The RED is committed.");
    assert_end(rows.last().unwrap(), "ok");
}
#[test]
fn claude_stream_result_gives_the_same_session_end() {
    for late in [false, true] {
        for record in [false, true] {
            let c = Case::new("116-result");
            let stream = format!(
                "{STREAM}{}",
                if late {
                    "{\"type\":\"system\",\"subtype\":\"late\"}\n"
                } else {
                    ""
                }
            );
            let runner = custom(&c, &stream, "", 0);
            let runner = if record {
                runner.with_events(events(&c))
            } else {
                runner
            };
            let got = end(runner.run(&req(&c, "claude", Phase::Red, 30)));
            assert_eq!(got.exit_code(), Some(0));
            assert!(!got.timed_out());
            assert_eq!(got.error(), None);
            assert_eq!(got.final_message(), Some("The RED is committed."));
            assert_eq!(counts(&got), [10, 30, 20, 40, 5]);
            assert_eq!(got.cost_usd(), Some(0.25));
            assert_eq!(
                got.session_id(),
                Some("00000000-0000-0000-0000-000000000000")
            );
        }
    }
}
#[test]
fn a_claude_stream_without_exactly_one_result_is_unreadable() {
    let result = STREAM.lines().last().unwrap();
    for stream in [
        format!("{STREAM}{result}\n"),
        include_str!("fixtures/claude-stream-head.jsonl").into(),
    ] {
        let c = Case::new("116-unreadable");
        let got = end(custom(&c, &stream, "", 1).with_events(events(&c)).run(&req(
            &c,
            "claude",
            Phase::Red,
            30,
        )));
        assert_eq!(got.exit_code(), Some(1));
        assert_eq!(got.final_message(), None);
        assert!(
            got.error()
                .unwrap()
                .starts_with("claude output cannot be read: ")
        );
    }
}
#[test]
fn tool_outputs_file_contents_and_thinking_never_reach_the_file() {
    let c = Case::new("116-no-bodies");
    run(&c, Phase::Red);
    let rows = red_lines(&c);
    assert_eq!(rows.len(), 8);
    let all = fs::read_to_string(item(&c).join("1-red.jsonl")).unwrap();
    for hidden in [
        "TOOL-OUTPUT-BODY",
        "FILE-CONTENT-BODY",
        "THINKING-BODY",
        "SECOND-LINE-BODY",
        "rate_limit",
        "permissionMode",
    ] {
        assert!(!all.contains(hidden), "leaked {hidden}");
    }
}
#[test]
fn mask_hides_secrets_and_keeps_plain_text() {
    assert_eq!(MASK, "[masked]");
    let secrets = vec!["s3cr3t-value-123".into(), "short".into()];
    for (input, expected) in [
        ("value s3cr3t-value-123 here", "value [masked] here"),
        ("short stays", "short stays"),
        ("key sk-ant-api03-abcdefghijklmnop end", "key [masked] end"),
        ("ghp_abcdefghijklmnopqrstuvwxyz0123", "[masked]"),
        ("AKIAABCDEFGHIJKLMNOP", "[masked]"),
        (
            "Authorization: Bearer abc.def-1/x next",
            "Authorization: Bearer [masked] next",
        ),
        ("OPENAI_API_KEY=xyz123 next", "OPENAI_API_KEY=[masked] next"),
        ("\"password\": \"hunter2\"", "\"password\": \"[masked]\""),
        ("token: abc", "token: [masked]"),
        ("aB3dE5gH7jK9mN1pQ3sT5vW7yZ9bC1dE3", "[masked]"),
        (
            "-----BEGIN RSA PRIVATE KEY-----\nbody\n-----END RSA PRIVATE KEY-----",
            "[masked]",
        ),
        (
            "git commit 3042274a8e0c6f1b2d4e5f60718293a4b5c6d7e8 on main",
            "git commit 3042274a8e0c6f1b2d4e5f60718293a4b5c6d7e8 on main",
        ),
        (
            "cargo test the_deadline_stops_the_childs_descendants_at_every_depth",
            "cargo test the_deadline_stops_the_childs_descendants_at_every_depth",
        ),
        (
            "/work/project/crates/orq-core/tests/gate_echo.rs: exit 0",
            "/work/project/crates/orq-core/tests/gate_echo.rs: exit 0",
        ),
        ("sk-short", "sk-short"),
    ] {
        assert_eq!(mask(input, &secrets), expected, "input: {input}");
    }
    // Longest explicit secrets are replaced first; seven characters stay visible.
    assert_eq!(
        mask(
            "abcdefghij abcdefgh 1234567",
            &["abcdefgh".into(), "abcdefghij".into(), "1234567".into()]
        ),
        "[masked] [masked] 1234567"
    );
}
#[test]
fn the_sessions_secret_environment_values_are_masked() {
    let c = Case::new("116-environment");
    let stream = format!(
        "{}{}{}{}",
        assistant(
            json!([{"type":"text","text":"found MY_PLAIN=1 and the value zz-not-a-token-9 in .env"}])
        ),
        assistant(
            json!([{"type":"tool_use","id":"keys","name":"Bash","input":{"command":"cargo test --test session_keys"}}])
        ),
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"keys","content":"ignored"}]}}),
        format_args!("\n{STREAM}")
    );
    let runner = custom(&c, &stream, "", 0)
        .with_environment(&[
            ("PATH", "/usr/bin:/bin"),
            ("SERVICE_API_TOKEN", "zz-not-a-token-9"),
            ("MY_PLAIN", "zz-not-a-token-9-plain"),
        ])
        .with_events(events(&c));
    end(runner.run(&req(&c, "claude", Phase::Red, 30)));
    let rows = red_lines(&c);
    assert_eq!(
        rows[1]["summary"],
        "found MY_PLAIN=1 and the value [masked] in .env"
    );
    assert_eq!(rows[1]["text"], rows[1]["summary"]);
    assert_eq!(
        rows[3]["summary"],
        "Bash: cargo test --test session_keys: ok"
    );
}
#[test]
fn long_summaries_and_texts_are_cut_and_flagged() {
    assert_eq!(SUMMARY_CHARS, 300);
    assert_eq!(TEXT_CHARS, 2000);
    let c = Case::new("116-cut");
    let stream = format!(
        "{}{}{}\n{STREAM}",
        assistant(json!([{"type":"text","text":format!("é line one\n{}", "word ".repeat(1000))}])),
        assistant(
            json!([{"type":"tool_use","id":"long","name":"Bash","input":{"command":format!("echo {}", "a".repeat(400))}}])
        ),
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"long"}]}})
    );
    end(custom(&c, &stream, "", 0)
        .with_events(events(&c))
        .run(&req(&c, "claude", Phase::Red, 30)));
    let rows = red_lines(&c);
    let msg = &rows[1];
    let summary = msg["summary"].as_str().unwrap();
    let text = msg["text"].as_str().unwrap();
    assert_eq!(summary.chars().count(), 300);
    assert!(summary.starts_with("é line one word word"));
    assert!(!summary.contains('\n'));
    assert_eq!(text.chars().count(), 2000);
    assert!(text.starts_with("é line one\nword "));
    assert_eq!(msg["truncated"], true);
    assert_eq!(rows[0]["truncated"], false);
    for v in &rows[2..4] {
        assert_eq!(v["summary"].as_str().unwrap().chars().count(), 300);
        assert_eq!(v["truncated"], true);
    }
    assert!(rows[3]["summary"].as_str().unwrap().ends_with("aaa: ok"));
}
#[test]
fn sessions_are_numbered_per_item_and_seq_continues_across_runs() {
    let c = Case::new("116-numbering");
    let shared = events(&c);
    for (agent, phase) in [("claude", Phase::Red), ("codex", Phase::Green)] {
        let spec = Fake {
            stdout: if agent == "claude" {
                &["claude-stream.jsonl"]
            } else {
                &["codex-red-events.jsonl"]
            },
            ..Fake::default()
        };
        end(c
            .runner(&spec)
            .with_events(shared.clone())
            .run(&req(&c, agent, phase, 30)));
    }
    run(&c, Phase::Fix);
    assert_eq!(
        names(&item(&c)),
        ["1-red.jsonl", "2-green.jsonl", "3-fix.jsonl"]
    );
    let mut seq = 0;
    for name in names(&item(&c)) {
        let rows = lines(&item(&c).join(name));
        assert_eq!(rows[0]["kind"], "session_start");
        assert_end(rows.last().unwrap(), "ok");
        for row in rows {
            seq += 1;
            assert_eq!(row["seq"], seq);
        }
    }
}
#[test]
fn an_item_keeps_its_last_three_sessions() {
    assert_eq!(KEPT_SESSIONS, 3);
    let c = Case::new("116-retention");
    for phase in [Phase::Red, Phase::Green, Phase::Fix, Phase::Fix] {
        run(&c, phase);
    }
    assert_eq!(
        names(&item(&c)),
        ["2-green.jsonl", "3-fix.jsonl", "4-fix.jsonl"]
    );
    assert_eq!(lines(&item(&c).join("4-fix.jsonl"))[0]["seq"], 25);
}
#[test]
fn the_events_file_drops_its_oldest_lines_at_its_cap() {
    assert_eq!(EVENTS_CAP, 1_048_576);
    let c = Case::new("116-cap");
    end(custom(&c, &large_stream(), "", 0)
        .with_events(events(&c))
        .run(&req(&c, "claude", Phase::Red, 30)));
    let file = item(&c).join("1-red.jsonl");
    assert!(fs::metadata(&file).expect("events file").len() <= EVENTS_CAP as u64);
    let rows = lines(&file);
    assert_ne!(rows[0]["kind"], "session_start");
    assert!(rows[0]["seq"].as_u64().unwrap() > 1);
    assert_end(rows.last().unwrap(), "ok");
    assert_eq!(rows.last().unwrap()["seq"], 1507);
    for pair in rows.windows(2) {
        assert_eq!(
            pair[1]["seq"].as_u64().unwrap(),
            pair[0]["seq"].as_u64().unwrap() + 1
        );
    }
}

// Always release and join blocked children even when the RED assertion fails.
fn wait_for_message(
    c: &Case,
    runner: &Arc<AgentCli>,
    rx: &mpsc::Receiver<Result<SessionEnd, ToolError>>,
) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        if fs::read_to_string(item(c).join("1-red.jsonl")).is_ok_and(|s| {
            s.lines()
                .any(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == "message"))
        }) {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(c.rec.join("go"), "go").unwrap();
    runner.stop_session();
    let _ = rx.recv_timeout(Duration::from_secs(10));
    false
}
fn start(
    c: &Case,
    runner: &Arc<AgentCli>,
) -> (
    thread::JoinHandle<()>,
    mpsc::Receiver<Result<SessionEnd, ToolError>>,
) {
    let req = req(c, "claude", Phase::Red, 30);
    let runner = Arc::clone(runner);
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let _ = tx.send(runner.run(&req));
    });
    (handle, rx)
}
#[test]
fn events_are_written_while_the_session_runs() {
    let c = Case::new("116-live");
    let extra = format!(
        "i=0; while [ ! -f \"$rec/go\" ]; do i=$((i+1)); [ \"$i\" -lt 600 ] || exit 97; /bin/sleep 0.05; done\n/bin/cat {}",
        quote(&fixture("claude-stream-tail.jsonl"))
    );
    let runner = Arc::new(
        custom(
            &c,
            include_str!("fixtures/claude-stream-head.jsonl"),
            &extra,
            0,
        )
        .with_events(events(&c))
        .with_cancel(Cancel::new()),
    );
    let (handle, rx) = start(&c, &runner);
    let live = wait_for_message(&c, &runner, &rx);
    if !live {
        handle.join().unwrap();
        assert!(live, "no message event while child ran");
        return;
    }
    let before = red_lines(&c);
    let pending = matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty));
    fs::write(c.rec.join("go"), "go").unwrap();
    let got = rx.recv_timeout(Duration::from_secs(10)).unwrap();
    handle.join().unwrap();
    assert!(pending);
    assert!(!before.iter().any(|v| v["kind"] == "session_end"));
    assert_eq!(end(got).error(), None);
    assert_end(red_lines(&c).last().unwrap(), "ok");
}
#[test]
fn session_end_says_failed_or_refused() {
    let c = Case::new("116-end-results");
    let failed = json!({"type":"result","subtype":"error_during_execution","is_error":true,"result":"failed"}).to_string();
    let got = end(custom(&c, &failed, "", 1).with_events(events(&c)).run(&req(
        &c,
        "claude",
        Phase::Red,
        30,
    )));
    assert!(got.error().is_some());
    let refused = c
        .runner(&Fake {
            stdout: &[],
            stderr: &["claude-sandbox-stderr.txt"],
            code: 1,
            ..Fake::default()
        })
        .with_events(events(&c))
        .run(&req(&c, "claude", Phase::Green, 30));
    assert!(refused.is_err());
    let got = end(custom(&c, "", "exec /bin/sleep 30", 0)
        .with_events(events(&c))
        .run(&req(&c, "claude", Phase::Fix, 1)));
    assert!(got.timed_out());
    for (name, outcome, summary) in [
        ("1-red.jsonl", "failed", "red session ended: failed"),
        ("2-green.jsonl", "refused", "green session ended: refused"),
        ("3-fix.jsonl", "failed", "fix session ended: failed"),
    ] {
        let rows = lines(&item(&c).join(name));
        let last = rows.last().unwrap();
        assert_end(last, outcome);
        assert_eq!(last["summary"], summary);
    }
}
#[test]
fn a_stopped_session_ends_interrupted() {
    let c = Case::new("116-interrupted");
    let runner = Arc::new(
        custom(
            &c,
            include_str!("fixtures/claude-stream-head.jsonl"),
            "exec /bin/sleep 30",
            0,
        )
        .with_events(events(&c))
        .with_cancel(Cancel::new()),
    );
    let (handle, rx) = start(&c, &runner);
    let live = wait_for_message(&c, &runner, &rx);
    if !live {
        handle.join().unwrap();
        assert!(live, "no message event before stop");
        return;
    }
    let stopped = runner.stop_session();
    let got = rx.recv_timeout(Duration::from_secs(10)).unwrap();
    handle.join().unwrap();
    assert_eq!(stopped, Some((Phase::Red, "claude")));
    assert!(matches!(got, Err(ToolError::Cancelled { .. })));
    assert_end(red_lines(&c).last().unwrap(), "interrupted");
}
#[test]
fn an_events_folder_that_cannot_be_used_never_changes_the_session() {
    for link in [true, false] {
        let c = Case::new("116-unusable");
        fs::create_dir_all(folder(&c)).unwrap();
        let target = c.root.join("untouched");
        fs::create_dir(&target).unwrap();
        let path = folder(&c).join("events");
        if link {
            symlink(&target, &path).unwrap();
        } else {
            fs::write(&path, "unchanged").unwrap();
        }
        let baseline = end(custom(&c, STREAM, "", 0).run(&req(&c, "claude", Phase::Red, 30)));
        let recorded = end(custom(&c, STREAM, "", 0).with_events(events(&c)).run(&req(
            &c,
            "claude",
            Phase::Red,
            30,
        )));
        assert_eq!(recorded, baseline);
        assert!(names(&target).is_empty());
        if !link {
            assert_eq!(fs::read_to_string(path).unwrap(), "unchanged");
        }
    }
}
#[test]
fn the_draft_runner_names_its_role_draft() {
    let c = Case::new("116-draft");
    let d = DraftCli::new(custom(&c, STREAM, "", 0).with_events(events(&c)));
    let req = request(
        &role("claude", None, None),
        Phase::Green,
        &c.project,
        PROMPT,
        30,
    );
    d.start(&req).unwrap();
    end(d.wait());
    assert_eq!(names(&item(&c)), ["1-draft.jsonl"]);
    let rows = lines(&item(&c).join("1-draft.jsonl"));
    assert_eq!(rows[0]["summary"], "draft session started: claude");
    assert_eq!(rows[0]["model"], Value::Null);
    for row in rows {
        assert_eq!(row["role"], "draft");
    }
}
#[test]
fn a_fifo_in_the_events_folder_never_blocks_the_session() {
    let c = Case::new("116-fifo");
    fs::create_dir_all(item(&c)).unwrap();
    for name in ["1-red.jsonl", "2-red.jsonl.tmp"] {
        assert!(
            Command::new("mkfifo")
                .arg(item(&c).join(name))
                .status()
                .unwrap()
                .success()
        );
    }
    let stream = large_stream();
    let baseline = end(custom(&c, &stream, "", 0).run(&req(&c, "claude", Phase::Red, 30)));
    let runner = custom(&c, &stream, "", 0).with_events(events(&c));
    let req = req(&c, "claude", Phase::Red, 30);
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let _ = tx.send(runner.run(&req));
    });
    let received = rx.recv_timeout(Duration::from_secs(30));
    // Rescue a regression so the test does not leave a permanently blocked drain thread.
    if received.is_err() {
        use std::fs::OpenOptions;
        for name in ["1-red.jsonl", "2-red.jsonl.tmp"] {
            let _ = OpenOptions::new()
                .read(true)
                .write(true)
                .open(item(&c).join(name));
        }
    }
    let got = received.expect("FIFO must never block events writing");
    handle.join().unwrap();
    assert_eq!(end(got), baseline);
}

#[test]
fn a_multiline_pattern_keeps_its_lines_in_one_summary_line() {
    let c = Case::new("116-multiline-pattern");
    let stream = format!(
        "{}{}\n{}{}\n{STREAM}",
        assistant(
            json!([{"type":"tool_use","id":"g","name":"Grep","input":{"pattern":"alpha\nbeta"}}])
        ),
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"g"}]}}),
        assistant(
            json!([{"type":"tool_use","id":"b","name":"Bash","input":{"command":"echo one\necho two"}}])
        ),
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"b"}]}})
    );
    end(custom(&c, &stream, "", 0)
        .with_events(events(&c))
        .run(&req(&c, "claude", Phase::Red, 30)));
    let rows = red_lines(&c);
    let tools: Vec<_> = rows
        .iter()
        .filter(|row| row["kind"] == "tool")
        .take(4)
        .map(|row| {
            (
                row["summary"].as_str().unwrap(),
                row["truncated"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        tools,
        [
            ("Grep: alpha beta", false),
            ("Grep: alpha beta: ok", false),
            ("Bash: echo one", false),
            ("Bash: echo one: ok", false),
        ]
    );
}

#[test]
fn a_torn_utf8_tail_never_resets_seq() {
    use std::io::Write;

    let c = Case::new("116-torn-utf8-tail");
    run(&c, Phase::Red);
    let file = item(&c).join("1-red.jsonl");
    let h = lines(&file)
        .iter()
        .map(|row| row["seq"].as_u64().unwrap())
        .max()
        .unwrap();
    fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .unwrap()
        .write_all(b"{\"seq\":999,\"kind\":\"message\",\"summary\":\"caf\xc3")
        .unwrap();

    run(&c, Phase::Red);
    assert_eq!(names(&item(&c)), ["1-red.jsonl", "2-red.jsonl"]);
    let rows = lines(&item(&c).join("2-red.jsonl"));
    assert_eq!(rows[0]["seq"], h + 1);
    for pair in rows.windows(2) {
        assert!(pair[1]["seq"].as_u64().unwrap() > pair[0]["seq"].as_u64().unwrap());
    }
}
