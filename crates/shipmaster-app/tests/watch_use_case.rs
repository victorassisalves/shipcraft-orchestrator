//! Item 117: the real item 116 writer and the read use case agree on their line shape.
#![cfg(unix)]
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use serde_json::{Value, json};
use shipmaster_adapter_agent::{AgentCli, events::ItemEvents};
use shipmaster_app::{
    json::watch_document,
    watch::{self, FOLLOW_POLL, WATCH_LIMIT, WATCH_LIMIT_MAX},
};
use shipmaster_core::{AgentRunner, Phase, Role, SessionRequest, Timestamp};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn a_session_the_writer_streamed_reads_back_through_watch() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "117-writer-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(root.join("p1")).unwrap();
    let root = root.canonicalize().unwrap();
    let _guard = Folder(root.clone());
    let q = root.join("q.toml");
    fs::write(
        &q,
        format!(
            "[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n",
            json!(root.join("p1"))
        ),
    )
    .unwrap();
    let stream = [
        json!({"type":"system","subtype":"init","permissionMode":"auto"}),
        json!({"type":"assistant","message":{"content":[{"type":"thinking","thinking":"THINKING-BODY"},{"type":"text","text":"I will read the RED brief."}]}}),
        json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"bash1","name":"Bash","input":{"command":"cargo test -p shipmaster-core --test gate_echo\necho SECOND-LINE-BODY"}}]}}),
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"bash1","content":"TOOL-OUTPUT-BODY"}]},"tool_use_result":"TOOL-OUTPUT-BODY"}),
        json!({"type":"result","subtype":"success","is_error":false,"result":"The RED is committed.","session_id":"00000000-0000-0000-0000-000000000000","total_cost_usd":0.25,"usage":{"input_tokens":10,"output_tokens":40}}),
    ];
    let data = root.join("stream.jsonl");
    fs::write(
        &data,
        stream.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
    let program = root.join("claude");
    // Stream data is a separate file; no event text is executable shell input.
    let quoted = format!("'{}'", data.to_str().unwrap().replace('\'', "'\\''"));
    fs::write(
        &program,
        format!("#!/bin/sh\n/bin/cat >/dev/null\n/bin/cat {quoted}\n"),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let events = ItemEvents::new(&root.join("q.toml.orq"), "p1-901");
    let agent = AgentCli::with_programs(&program, &program)
        .with_environment(&[("PATH", "/usr/bin:/bin")])
        .with_events(events.clone());
    let role = Role {
        agent: "claude".into(),
        model: Some("claude-opus-5-5".into()),
        effort: None,
    };
    let request = SessionRequest::new(
        &role,
        Phase::Red,
        &root.join("p1"),
        "You are the RED session. Do this phase only.",
        Duration::from_secs(15),
    );
    let end = agent.run(&request).unwrap();
    assert_eq!(end.final_message(), Some("The RED is committed."));
    let page = watch::watch(&q, "p1", "901", 0, 100).unwrap();
    let rows: Vec<_> = page
        .events
        .iter()
        .map(|v| {
            (
                v["seq"].as_u64().unwrap(),
                v["kind"].as_str().unwrap(),
                v["summary"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                1,
                "session_start",
                "red session started: claude claude-opus-5-5"
            ),
            (2, "message", "I will read the RED brief."),
            (
                3,
                "tool",
                "Bash: cargo test -p shipmaster-core --test gate_echo"
            ),
            (
                4,
                "tool",
                "Bash: cargo test -p shipmaster-core --test gate_echo: ok"
            ),
            (5, "result", "result: success"),
            (6, "session_end", "red session ended: ok"),
        ]
    );
    for e in &page.events {
        assert_eq!(e["role"], "red");
        assert_eq!(e["agent"], "claude");
        assert_eq!(e["model"], "claude-opus-5-5");
        assert_eq!(e["session"], 1);
        assert!(Timestamp::parse(e["at"].as_str().unwrap()).is_some());
    }
    assert_eq!(page.events[5]["result"], "ok");
    assert_eq!(page.next, "6");
    assert!(!page.more);
    assert!(!page.live);
    assert_eq!(page.dropped_before, None);
    assert_eq!(
        page.sessions,
        vec![
            json!({"agent":"claude","model":"claude-opus-5-5","role":"red","session":1,"state":"ended"})
        ]
    );
    for body in ["THINKING-BODY", "TOOL-OUTPUT-BODY", "SECOND-LINE-BODY"] {
        assert!(!format!("{:?}", page.events).contains(body));
    }
    let read = events.read(0, 100).unwrap();
    assert_eq!(read.events, page.events);
    assert_eq!(read.after, 0);
    assert!(!read.more);
    assert_eq!(read.dropped_before, None);
    assert_eq!(read.sessions.len(), 1);
    let session = &read.sessions[0];
    assert_eq!(session.session, 1);
    assert_eq!(session.role, "red");
    assert_eq!(session.agent, "claude");
    assert_eq!(session.model.as_deref(), Some("claude-opus-5-5"));
    assert!(session.ended);
    assert_eq!(session.first_at, page.events[0]["at"].as_str().unwrap());
    assert_eq!(
        watch_document(&page),
        json!({"schema":shipmaster_core::WATCH_SCHEMA,"version":shipmaster_core::WATCH_VERSION,"events":page.events,"sessions":page.sessions,"next":"6","more":false,"live":false,"dropped_before":null})
    );
    assert_eq!(WATCH_LIMIT, 100);
    assert_eq!(WATCH_LIMIT_MAX, 1000);
    assert_eq!(FOLLOW_POLL, Duration::from_millis(500));
    for (s, n) in [
        ("0", Some(0)),
        ("6", Some(6)),
        ("18446744073709551615", Some(u64::MAX)),
        ("18446744073709551616", None),
        ("", None),
        ("+5", None),
        ("-1", None),
        ("x", None),
    ] {
        assert_eq!(watch::cursor(s), n, "{s}");
    }
    // Both clamped endpoints: at least one event, and never more than the maximum.
    assert_eq!(watch::watch(&q, "p1", "901", 0, 0).unwrap().events.len(), 1);
    assert_eq!(
        watch::watch(&q, "p1", "901", 0, usize::MAX)
            .unwrap()
            .events
            .len(),
        6
    );
    let mut emitted = Vec::<Value>::new();
    watch::follow(&q, "p1", "901", 0, &mut |e| {
        emitted.push(e.clone());
        false
    })
    .unwrap();
    assert_eq!(emitted, page.events[..1]);
    assert!(
        watch::watch_text(&q, "p1", "901", &page)
            .starts_with(concat!(me!(), " watch p1 901: not live\n"))
    );
}
