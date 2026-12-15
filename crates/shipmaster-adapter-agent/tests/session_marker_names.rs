#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::session_keeps;
use shipmaster_core::{AgentRunner, Phase};
use std::ffi::OsStr;
use support::*;

#[test]
fn every_session_gets_both_markers_replacing_inherited_values() {
    for agent in ["codex", "claude"] {
        for phase in [Phase::Red, Phase::Green, Phase::Fix] {
            for item in ["125", ""] {
                let c = Case::new("125-session-markers");
                let runner = c
                    .runner(&Fake::default())
                    .with_environment(&[
                        ("PATH", "/usr/bin:/bin"),
                        ("SHIPMASTER_SESSION", "outer-new"),
                        ("ORQ_SESSION", "outer-old"),
                        ("SHIPMASTER_SESSIONS", "a"),
                    ])
                    .with_item(item);
                let got = end(runner.run(&request(
                    &role(agent, None, None),
                    phase,
                    &c.project,
                    PROMPT,
                    20,
                )));
                assert!(!got.timed_out());
                let env = c.text("env");
                let mut markers: Vec<_> = env
                    .lines()
                    .filter(|l| {
                        l.starts_with("SHIPMASTER_SESSION=") || l.starts_with("ORQ_SESSION=")
                    })
                    .collect();
                markers.sort();
                let value = if item.is_empty() { "1" } else { item };
                assert_eq!(
                    markers,
                    [
                        format!("ORQ_SESSION={value}"),
                        format!("SHIPMASTER_SESSION={value}")
                    ],
                    "{agent} {phase:?} {item:?}"
                );
                assert!(!env.contains("outer-new") && !env.contains("outer-old"));
                assert!(env.lines().any(|l| l == "SHIPMASTER_SESSIONS=a"));
            }
        }
    }
}

#[test]
fn sessions_keep_shipmaster_and_orq_variables() {
    for agent in ["codex", "claude", "other"] {
        for name in [
            "SHIPMASTER_SESSION",
            "SHIPMASTER_X",
            "SHIPMASTER_",
            "ORQ_SESSION",
            "ORQ_X",
            "LC_TEST",
        ] {
            assert!(session_keeps(agent, OsStr::new(name)), "{agent}: {name}");
        }
        for name in ["SHIPMASTERX", "shipmaster_session", "XSHIPMASTER_SESSION"] {
            assert!(!session_keeps(agent, OsStr::new(name)), "{agent}: {name}");
        }
    }
}
