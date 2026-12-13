include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, LiveSession, Phase, SessionProbe, ToolError};
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use support::*;

#[test] // AC 13
fn session_file_records_group_and_phase_then_empties_and_prepare_failure_never_spawns() {
    for (agent, phase) in [("codex", Phase::Red), ("claude", Phase::Green)] {
        let c = Case::new(agent);
        let d = c.root.join("g");
        fs::create_dir(&d).unwrap();
        let sf = d.join("orq/session.json");
        let wait = format!(
            "n=0\nwhile [ ! -s {} ]; do n=$((n+1)); [ \"$n\" -le 200 ] || exit 97; /bin/sleep 0.05; done\n/bin/cp {} \"$rec/session.copy\"\nprintf '%s\\n' \"$$\" > \"$rec/session.pid\"\n",
            quote(&sf),
            quote(&sf)
        );
        // support prints stdout before extra; put the wait ahead of those prints in this
        // case's generated fake, keeping its existing argument, cwd and process records.
        let spec = Fake {
            stdout: if agent == "codex" {
                &["codex-red-events.jsonl"]
            } else {
                &["claude-green-result.json"]
            },
            ..Fake::default()
        };
        let program = c.fake(agent, &spec);
        let script = fs::read_to_string(&program).unwrap();
        let marker = format!("/bin/cat {}\n", quote(&fixture(spec.stdout[0])));
        fs::write(
            &program,
            script.replace(&marker, &format!("{wait}{marker}")),
        )
        .unwrap();
        let runner = AgentCli::with_programs(&program, &program)
            .with_environment(&[("PATH", "/usr/bin:/bin")]);
        let req =
            request(&role(agent, None, None), phase, &c.project, PROMPT, 20).with_session_dir(&d);
        let got = end(runner.run(&req));
        assert_eq!(got.exit_code(), Some(0), "{agent}: {got:?}");
        let copy = c.text("session.copy");
        assert!(copy.ends_with('\n'));
        assert_eq!(copy.lines().count(), 1);
        let pid: u32 = c.text("session.pid").trim().parse().unwrap();
        assert_eq!(
            copy,
            format!(
                "{{\"v\":1,\"pgid\":{pid},\"phase\":\"{}\"}}\n",
                phase.name()
            )
        );
        let value: Value = serde_json::from_str(&copy).unwrap();
        assert_eq!(value, json!({"v":1,"pgid":pid,"phase":phase.name()}));
        assert_eq!(fs::read(&sf).unwrap(), b"");
        assert_eq!(fs::read_dir(d.join("orq")).unwrap().count(), 1);
    }
    let c = Case::new("no-session-dir");
    let d = c.root.join("g");
    fs::create_dir(&d).unwrap();
    end(c.runner(&Fake::default()).run(&request(
        &role("codex", None, None),
        Phase::Red,
        &c.project,
        PROMPT,
        20,
    )));
    assert_eq!(fs::read_dir(&d).unwrap().count(), 0);
    let c = Case::new("prepare-failure");
    let f = c.root.join("f");
    fs::write(&f, "file").unwrap();
    let got = c.runner(&Fake::default()).run(
        &request(
            &role("codex", None, None),
            Phase::Red,
            &c.project,
            PROMPT,
            20,
        )
        .with_session_dir(&f),
    );
    match got {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "session file");
            assert!(
                detail.starts_with(&format!("cannot write {}/orq/session.json: ", f.display())),
                "{detail}"
            );
        }
        other => panic!("expected session file failure: {other:?}"),
    }
    c.never_ran();
}
struct Sleep(Child);
impl Drop for Sleep {
    fn drop(&mut self) {
        let _ = Command::new("/bin/kill")
            .args(["-s", "KILL", "--", &format!("-{}", self.0.id())])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = self.0.wait();
    }
}
#[test] // AC 14
fn probe_checks_strict_session_line_and_never_signals_live_group() {
    let c = Case::new("probe");
    let d = c.root.join("g");
    fs::create_dir(&d).unwrap();
    let sf = d.join("orq/session.json");
    let runner = AgentCli::new();
    assert_eq!(runner.running(&d).unwrap(), None);
    fs::create_dir(d.join("orq")).unwrap();
    fs::write(&sf, "").unwrap();
    assert_eq!(runner.running(&d).unwrap(), None);
    for line in [
        "garbage",
        "{\"v\":1}",
        "{\"v\":1,\"pgid\":1,\"phase\":\"green\"}\n",
        "{\"v\":1,\"pgid\":\"7\",\"phase\":\"green\"}\n",
    ] {
        fs::write(&sf, line).unwrap();
        assert_eq!(
            runner.running(&d),
            Err(ToolError::Failed {
                what: "session file".into(),
                detail: format!(
                    "cannot read {}: not a session line {me} wrote; empty it once no {me} session runs",
                    sf.display(),
                    me = me!()
                )
            }),
            "{line}"
        );
    }
    let mut sleep = Sleep(
        Command::new("/bin/sleep")
            .arg("30")
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let pid = sleep.0.id();
    fs::write(
        &sf,
        format!("{{\"v\":1,\"pgid\":{pid},\"phase\":\"green\"}}\n"),
    )
    .unwrap();
    assert_eq!(
        runner.running(&d).unwrap(),
        Some(LiveSession::new(pid, sf.to_str().unwrap()))
    );
    assert!(
        sleep.0.try_wait().unwrap().is_none(),
        "probe must not signal"
    );
    assert!(
        Command::new("/bin/kill")
            .args(["-s", "KILL", "--", &format!("-{pid}")])
            .status()
            .unwrap()
            .success()
    );
    sleep.0.wait().unwrap();
    assert_eq!(runner.running(&d).unwrap(), None);
    // The guard has reaped the group; disarm by dropping now, before PID reuse.
    drop(sleep);
    fs::remove_file(&sf).unwrap();
    fs::create_dir(&sf).unwrap();
    match runner.running(&d) {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "session file");
            assert!(detail.starts_with(&format!("cannot read {}: ", sf.display())));
        }
        other => panic!("directory read must fail: {other:?}"),
    }
}
