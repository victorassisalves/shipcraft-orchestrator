//! Item 071: a queue run records the time of the try that takes its item lock.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::Value;
use shipmaster_core::Timestamp;
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Child, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));

struct Run {
    child: Child,
    reaped: bool,
}
impl Drop for Run {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}
fn sleep_until(deadline: Instant) {
    thread::sleep(deadline.saturating_duration_since(Instant::now()));
}

#[test]
fn a_queue_run_that_waits_for_its_item_lock_records_the_time_it_took_it() {
    let c = Case::new("item-lock-since");
    let p1 = c.root.join("p1");
    c.init_at(&p1);
    for (name, content) in [
        (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
        (
            ".shipcraft/briefs/red.md",
            include_str!("fixtures/brief-red.md"),
        ),
        (
            ".shipcraft/briefs/green.md",
            include_str!("fixtures/brief-green.md"),
        ),
        ("README.md", "teh word\n"),
    ] {
        c.write_at(&p1, name, content);
    }
    c.write_at(
        &p1,
        "docs/items/item-901-readme-word.md",
        &include_str!("fixtures/item-901-readme-word.md")
            .replace("Lane: mechanical", "Lane: mechanical\nArea: Bad Name!"),
    );
    c.git_ok(&p1, &["add", "--all"]);
    c.git_ok(&p1, &["commit", "-m", "baseline"]);
    let script = c.root.join("bin/shipcraft");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\ncase \"$1\" in status) /bin/cat {} ;; *) exit 97 ;; esac\n",
            quote(&fixture("status.txt"))
        ),
    )
    .unwrap();
    fs::set_permissions(script, fs::Permissions::from_mode(0o755)).unwrap();
    let q = c.root.join("queues/q.toml");
    fs::create_dir_all(q.parent().unwrap()).unwrap();
    fs::create_dir(c.root.join("tmp")).unwrap();
    fs::write(
        &q,
        format!(
            "[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = {}\n",
            serde_json::to_string(p1.to_str().unwrap()).unwrap()
        ),
    )
    .unwrap();
    let lock = c.root.join("queues/q.toml.orq/items/p1-901.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(&lock, "{\"v\":1,\"pid\":4242,\"project\":\"p1\",\"id\":\"901\",\"areas\":\"*\",\"since\":\"2026-12-06T14:03:07.120Z\"}\n").unwrap();
    let reader = File::open(&lock).unwrap();
    reader.try_lock_shared().unwrap();
    let mut command = c.clean_command(Path::new(BIN), &p1);
    command
        .env("PATH", c.child_path())
        .env("TMPDIR", c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args([
            "run",
            p1.to_str().unwrap(),
            "901",
            &format!("--queue={}", q.display()),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for key in [
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "GITHUB_ENTERPRISE_TOKEN",
        "GH_HOST",
        "GH_REPO",
        "GH_CONFIG_DIR",
    ] {
        command.env_remove(key);
    }
    let start = Instant::now();
    let mut run = Run {
        child: command.spawn().unwrap(),
        reaped: false,
    };
    let pid = run.child.id();
    sleep_until(start + Duration::from_millis(400));
    let mark = now();
    sleep_until(start + Duration::from_millis(500));
    drop(reader);
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = run.child.try_wait().unwrap() {
            run.reaped = true;
            break status;
        }
        assert!(Instant::now() < deadline, "{me} exit deadline", me = me!());
        thread::sleep(Duration::from_millis(50));
    };
    use std::io::Read;
    let mut stdout = String::new();
    let mut stderr = String::new();
    run.child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    run.child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    let after = now();
    assert_eq!(status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    assert_eq!(
        stderr.lines().next(),
        Some(concat!(
            me!(),
            " refused: item file docs/items/item-901-readme-word.md cannot be read"
        ))
    );
    let holder: Value = serde_json::from_slice(&fs::read(&lock).unwrap()).unwrap();
    assert_eq!(holder["pid"], pid);
    assert_eq!(holder["areas"], "*");
    let since = Timestamp::parse(holder["since"].as_str().unwrap())
        .unwrap()
        .unix_millis();
    assert!(
        mark <= since && since <= after,
        "mark {mark} <= since {since} <= after {after}"
    );
}
