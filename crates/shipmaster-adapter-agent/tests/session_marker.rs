#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::{AgentCli, LEGACY_SESSION_MARKER, SESSION_MARKER, SESSION_MARKERS};
use shipmaster_core::{AgentRunner, Phase};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use support::*;

fn markers(env: &str) -> Vec<&str> {
    env.lines()
        .filter(|l| l.starts_with("ORQ_SESSION="))
        .collect()
}

fn run(case: &Case, runner: AgentCli, agent: &str, phase: Phase) -> String {
    let got = end(runner.run(&request(
        &role(agent, None, None),
        phase,
        &case.project,
        PROMPT,
        20,
    )));
    assert!(!got.timed_out());
    case.text("env")
}

#[test]
fn public_marker_name_and_builder_are_available() {
    assert_eq!(SESSION_MARKER, "SHIPMASTER_SESSION");
    assert_eq!(LEGACY_SESSION_MARKER, "ORQ_SESSION");
    assert_eq!(SESSION_MARKERS, ["SHIPMASTER_SESSION", "ORQ_SESSION"]);
    let _: AgentCli = AgentCli::new().with_item("029");
}

#[test]
fn every_agent_and_phase_gets_the_item_marker() {
    for agent in ["codex", "claude"] {
        for phase in [Phase::Red, Phase::Green, Phase::Fix] {
            let c = Case::new("session-marker-phases");
            let runner = c
                .runner(&Fake::default())
                .with_environment(&[("PATH", "/usr/bin:/bin"), ("KEEP", "1")])
                .with_item("029");
            let env = run(&c, runner, agent, phase);
            assert_eq!(markers(&env), ["ORQ_SESSION=029"], "{agent} {phase:?}");
            for line in ["KEEP=1", "PATH=/usr/bin:/bin"] {
                assert!(env.lines().any(|l| l == line));
            }
        }
    }
}

#[test]
fn last_item_replaces_only_the_exact_marker_and_preserves_its_value() {
    for agent in ["codex", "claude"] {
        let c = Case::new("session-marker-replacement");
        let runner = c
            .runner(&Fake::default())
            .with_item("stale-item-x")
            .with_environment(&[
                ("PATH", "/usr/bin:/bin"),
                ("ORQ_SESSION", "outer-marker"),
                ("ORQ_SESSIONS", "a"),
                ("ORQ_SESSION_ID", "b"),
                ("orq_session", "c"),
                ("SHIPCRAFT_ORQ", "d"),
            ])
            .with_item("item 029=x");
        let env = run(&c, runner, agent, Phase::Green);
        assert_eq!(markers(&env), ["ORQ_SESSION=item 029=x"]);
        assert!(!env.contains("outer-marker") && !env.contains("stale-item-x"));
        for line in ["ORQ_SESSIONS=a", "ORQ_SESSION_ID=b", "orq_session=c"] {
            assert!(env.lines().any(|l| l == line));
        }
        assert!(!env.lines().any(|l| l.starts_with("SHIPCRAFT_")));
    }
}

#[test]
fn fallback_and_item_before_environment_keep_the_marker_nonempty() {
    for agent in ["codex", "claude"] {
        for variant in 0..5 {
            let c = Case::new("session-marker-fallback");
            let runner = c.runner(&Fake::default());
            let base = [("PATH", "/usr/bin:/bin"), ("ORQ_SESSION", "outer-marker")];
            let (runner, expected) = match variant {
                0 => (runner.with_environment(&base[..1]), "ORQ_SESSION=1"),
                1 => (
                    runner.with_environment(&base[..1]).with_item(""),
                    "ORQ_SESSION=1",
                ),
                2 => (runner.with_environment(&base), "ORQ_SESSION=1"),
                3 => (
                    runner.with_item("029").with_environment(&base),
                    "ORQ_SESSION=029",
                ),
                _ => (
                    runner.with_item("   ").with_environment(&base),
                    "ORQ_SESSION=   ",
                ),
            };
            let env = run(&c, runner, agent, Phase::Red);
            assert_eq!(markers(&env), [expected], "{agent} variant {variant}");
            assert!(!env.contains("outer-marker"));
        }
    }
}

#[test]
fn an_inherited_marker_is_replaced_on_the_production_path() {
    if std::env::var_os("ORQ_ITEM029_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM029_CASE").unwrap());
        let got = end(AgentCli::new().with_item("029").run(&request(
            &role("codex", None, None),
            Phase::Fix,
            &root.join("project with spaces"),
            PROMPT,
            20,
        )));
        assert!(!got.timed_out());
        return;
    }
    let c = Case::new("session-marker-inherited");
    c.fake("codex", &Fake::default());
    let output = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "an_inherited_marker_is_replaced_on_the_production_path",
            "--nocapture",
        ])
        .env("ORQ_ITEM029_CHILD", "1")
        .env("ORQ_ITEM029_CASE", &c.root)
        .env("ORQ_SESSION", "outer-marker")
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", c.root.join("bin").display()),
        )
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        c.rec.join("argc").exists(),
        "the exact child test must actually run: {output:?}"
    );
    let env = c.text("env");
    assert_eq!(markers(&env), ["ORQ_SESSION=029"]);
    assert!(env.lines().any(|l| l == "ORQ_ITEM029_CHILD=1"));
    assert!(!env.contains("outer-marker"));
}
