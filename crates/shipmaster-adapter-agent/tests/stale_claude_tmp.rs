include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

fn tmp() -> PathBuf {
    fs::canonicalize("/tmp").unwrap()
}

fn dead_pid() -> u32 {
    let mut child = Command::new("/usr/bin/true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

fn claude_run(case: &Case, extra: &str) -> Result<SessionEnd, ToolError> {
    case.runner(&Fake {
        stdout: &["claude-green-result.json"],
        extra,
        ..Fake::default()
    })
    .run(&request(
        &role("claude", None, None),
        Phase::Green,
        &case.project,
        PROMPT,
        20,
    ))
}

fn group_alive(pgid: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", "--", &format!("-{pgid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn kind(path: &Path) -> &'static str {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => "link",
        Ok(meta) if meta.is_dir() => "dir",
        Ok(_) => "file",
        Err(_) => "none",
    }
}

fn remove(path: &Path) {
    // Never traverse a link to the case's target.
    if kind(path) == "dir" {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

fn folder(case: &Case) -> Option<PathBuf> {
    fs::read_to_string(case.rec.join("env"))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("CLAUDE_CODE_TMPDIR=").map(PathBuf::from))
}

fn pgid(case: &Case) -> Option<String> {
    fs::read_to_string(case.rec.join("pid"))
        .ok()
        .map(|pid| pid.trim().to_owned())
}

fn kill_group(pgid: &str) {
    let _ = Command::new("/bin/kill")
        .args(["-s", "KILL", "--", &format!("-{pgid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

#[test]
fn sweep_removes_only_empty_dead_pid_folders_before_claude_starts() {
    let d = dead_pid();
    let mut live = Command::new("/bin/sleep")
        .arg("60")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let l = live.id();
    let case = Case::new("stale-claude-tmp");
    let target = case.root.join("target");
    fs::create_dir(&target).unwrap();
    let rows = [
        (format!("orq-c{d}-0"), "none"),
        (format!("orq-c{d}-47"), "none"),
        (format!("orq-c{d}-1"), "dir"),
        (format!("orq-c{l}-0"), "dir"),
        (format!("orq-c1-{d}"), "dir"),
        (format!("orq-c0{d}-0"), "dir"),
        (format!("orq-c{d}-x"), "dir"),
        (format!("orq-c{d}-5-6"), "dir"),
        (format!("orq-c{d}-2"), "file"),
        (format!("orq-c{d}-3"), "link"),
    ];
    let base = tmp();
    let stage = base.join(format!("orq-c{d}-1.stage"));
    for (name, _) in &rows {
        remove(&base.join(name));
    }
    remove(&stage);
    let setup = (|| -> std::io::Result<()> {
        // Stage the nonempty folder so concurrent sweeps cannot see it empty.
        fs::create_dir(&stage)?;
        fs::write(stage.join("data"), "x")?;
        fs::rename(&stage, base.join(&rows[2].0))?;
        for (n, (name, _)) in rows.iter().enumerate() {
            let path = base.join(name);
            match n {
                2 => {}
                8 => fs::write(path, "file")?,
                9 => symlink(&target, path)?,
                _ => fs::create_dir(path)?,
            }
        }
        Ok(())
    })();
    let extra = format!(
        "if [ -e {} ]; then printf yes; else printf no; fi > \"$rec/swept\"",
        quote(&base.join(&rows[0].0))
    );
    let result = claude_run(&case, &extra);
    let swept = fs::read_to_string(case.rec.join("swept")).ok();
    let kinds: Vec<_> = rows
        .iter()
        .map(|(name, _)| kind(&base.join(name)))
        .collect();
    let data = fs::read_to_string(base.join(&rows[2].0).join("data")).ok();
    for (name, _) in &rows {
        remove(&base.join(name));
    }
    remove(&stage);
    let _ = live.kill();
    let _ = live.wait();
    assert!(setup.is_ok(), "cannot stage /tmp sweep entries: {setup:?}");
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        swept.as_deref(),
        Some("no"),
        "sweep must precede fake startup"
    );
    for ((name, expected), got) in rows.iter().zip(kinds) {
        assert_eq!(got, *expected, "{name}");
    }
    assert_eq!(data.as_deref(), Some("x"));
    assert!(target.is_dir());
}

#[test]
fn killed_orq_folder_is_swept_when_empty_and_kept_with_files() {
    if std::env::var_os("ORQ_ITEM047_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("ORQ_ITEM047_CASE").unwrap());
        let fake = root.join("bin").join("claude");
        let _ = AgentCli::with_programs(&fake, &fake)
            .with_environment(&[("PATH", "/usr/bin:/bin")])
            .run(&request(
                &role("claude", None, None),
                Phase::Green,
                &root.join("project with spaces"),
                PROMPT,
                60,
            ));
        return;
    }
    let mut orphans = Vec::new();
    // Keep each Case alive until the orphan sessions and folders have been cleaned.
    let cases = [
        Case::new("killed-orq-nonempty"),
        Case::new("killed-orq-empty"),
    ];
    for (n, case) in cases.iter().enumerate() {
        let extra = format!(
            "{}printf '%s\\n' \"$$\" > \"$rec/ready\"\nexec /bin/sleep 300",
            if n == 0 {
                "printf data > \"$CLAUDE_CODE_TMPDIR/data\"\n"
            } else {
                ""
            }
        );
        case.fake(
            "claude",
            &Fake {
                stdout: &["claude-green-result.json"],
                extra: &extra,
                ..Fake::default()
            },
        );
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "killed_orq_folder_is_swept_when_empty_and_kept_with_files",
                "--nocapture",
            ])
            .stdin(Stdio::null())
            .env("ORQ_ITEM047_CHILD", "1")
            .env("ORQ_ITEM047_CASE", &case.root)
            .env("PATH", "/usr/bin:/bin")
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(30);
        while !case.rec.join("ready").exists() && Instant::now() < until {
            if child.try_wait().ok().flatten().is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let ready = fs::read_to_string(case.rec.join("ready")).ok().is_some();
        let path = folder(case);
        let pid = pgid(case);
        let existed = path.as_deref().is_some_and(Path::exists);
        let _ = child.kill();
        let _ = child.wait();
        if n == 1
            && let Some(pid) = &pid
        {
            kill_group(pid);
            let until = Instant::now() + Duration::from_secs(5);
            while group_alive(pid) && Instant::now() < until {
                thread::sleep(Duration::from_millis(50));
            }
        }
        orphans.push((ready, path, pid, existed));
    }
    let case = Case::new("sweep-killed-orq");
    let result = claude_run(&case, "");
    let kinds: Vec<_> = orphans
        .iter()
        .map(|(_, path, _, _)| path.as_deref().map(kind))
        .collect();
    let data = orphans[0]
        .1
        .as_ref()
        .and_then(|path| fs::read_to_string(path.join("data")).ok());
    for (_, path, pid, _) in &orphans {
        if let Some(pid) = pid {
            let until = Instant::now() + Duration::from_secs(5);
            while group_alive(pid) && Instant::now() < until {
                kill_group(pid);
                thread::sleep(Duration::from_millis(10));
            }
        }
        if let Some(path) = path {
            let _ = fs::remove_dir_all(path);
        }
    }
    assert!(
        orphans.iter().all(|(ready, _, _, _)| *ready),
        "claude session did not start (inside a sandbox that denies /tmp this is expected; see Process)"
    );
    assert!(result.is_ok(), "{result:?}");
    assert!(
        orphans.iter().all(|(_, _, _, existed)| *existed),
        "both folders must exist while their {me} runs",
        me = me!()
    );
    assert_eq!(kinds[1], Some("none"));
    assert_eq!(kinds[0], Some("dir"));
    assert_eq!(data.as_deref(), Some("data"));
}
