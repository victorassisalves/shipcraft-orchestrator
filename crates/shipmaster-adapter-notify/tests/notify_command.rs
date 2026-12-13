include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_adapter_notify::{CommandNotifier, NOTIFY_TIMEOUT};
use shipmaster_core::{Notice, NoticeKind, Notifier, Sha, ToolError};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};
const B40: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
static SEQ: AtomicU64 = AtomicU64::new(0);
struct Case {
    d: PathBuf,
}
impl Case {
    fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(root).unwrap();
        let p = root.join(format!(
            "notify-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self {
            d: p.canonicalize().unwrap(),
        }
    }
    fn path(&self, name: &str) -> PathBuf {
        self.d.join(name)
    }
    fn q(&self, name: &str) -> String {
        format!(
            "'{}'",
            self.path(name).display().to_string().replace('\'', "'\\''")
        )
    }
    fn script(&self, name: &str, body: &str) -> PathBuf {
        let p = self.path(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap()
    }
    fn slow(&self) -> PathBuf {
        self.script("slow", &format!("printf '%s\\n' \"$$\" > {}\n/bin/sleep 30 &\nprintf '%s\\n' \"$!\" > {}\n/usr/bin/touch {}\nexec /bin/sleep 30", self.q("self.pid"),self.q("child.pid"),self.q("ready")))
    }
    fn gone(&self) {
        for name in ["self.pid", "child.pid"] {
            let pid: u32 = self.read(name).trim().parse().unwrap();
            assert!(pid > 1);
            let deadline = Instant::now() + Duration::from_secs(2);
            while alive(pid) {
                assert!(Instant::now() < deadline, "{name}: {pid} remains");
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        // Only the background sleep recorded by this case can outlive a broken adapter.
        if let Ok(s) = fs::read_to_string(self.path("child.pid"))
            && let Ok(pid) = s.trim().parse::<u32>()
            && pid > 1
            && alive(pid)
        {
            let _ = Command::new("/bin/kill")
                .args(["-s", "KILL", &pid.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = fs::remove_dir_all(&self.d);
    }
}
fn alive(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}
fn n() -> Notice {
    Notice::new(
        NoticeKind::MergeWait,
        "002",
        13,
        U,
        Sha::parse(B40).unwrap(),
    )
}
fn failed(detail: impl Into<String>) -> ToolError {
    ToolError::Failed {
        what: "notify".into(),
        detail: detail.into(),
    }
}
#[test] // Criterion 10: absolute path, regular file and mode boundaries.
fn constructor_refuses_relative_missing_directory_and_non_executable_paths() {
    let c = Case::new("invalid");
    assert_eq!(
        CommandNotifier::new(Path::new("bin/notify")).unwrap_err(),
        failed("bin/notify is not an absolute path")
    );
    fs::write(c.path("plain"), "no execute bit\n").unwrap();
    for p in [c.d.clone(), c.path("none"), c.path("plain")] {
        assert_eq!(
            CommandNotifier::new(&p).unwrap_err(),
            failed(format!("{} is not an executable regular file", p.display()))
        );
    }
}
#[test] // Criterion 10: resolving a link runs nothing.
fn constructor_canonicalizes_program_and_link_without_running_them() {
    let c = Case::new("valid");
    let p = c.script("ok", &format!("/usr/bin/touch {}; exit 0", c.q("ran")));
    symlink(&p, c.path("link")).unwrap();
    for path in [&p, &c.path("link")] {
        assert_eq!(CommandNotifier::new(path).unwrap().program(), p);
    }
    assert!(!c.path("ran").exists());
    assert_eq!(NOTIFY_TIMEOUT, Duration::from_secs(10));
}
#[test] // Criterion 11: data stays argv, output is discarded and cwd is safe.
fn notices_are_five_literal_arguments_with_control_characters_dropped() {
    let c = Case::new("argv");
    let p=c.script("rec",&format!("for a in \"$@\"; do printf '%s\\n' \"$a\" >> {}; done\n/bin/pwd -P > {}\nprintf 'NOISE\\n'\nprintf 'NOISE\\n' >&2\nexit 0",c.q("args"),c.q("cwd")));
    let notifier = CommandNotifier::new(&p).unwrap();
    assert_eq!(notifier.notify(&n()), Ok(()));
    let first = format!("merge-wait\n002\n13\n{U}\n{B40}\n");
    assert_eq!(c.read("args"), first);
    assert_eq!(c.read("cwd"), "/\n");
    assert_eq!(
        notifier.notify(&Notice::new(NoticeKind::CiCap, "002", 13, U, n().head())),
        Ok(())
    );
    let item = format!("a$(/usr/bin/touch {});b", c.path("pwned").display());
    let url = format!(
        "https://h/p q/'x'\u{1b}[0m;$(/usr/bin/touch {})",
        c.path("pwned").display()
    );
    assert_eq!(
        notifier.notify(&Notice::new(
            NoticeKind::MergeTimeout,
            &item,
            13,
            &url,
            n().head()
        )),
        Ok(())
    );
    assert_eq!(
        c.read("args"),
        format!(
            "{first}ci-cap\n002\n13\n{U}\n{B40}\nmerge-timeout\n{item}\n13\n{}\n{B40}\n",
            url.replace('\u{1b}', "")
        )
    );
    let mut files: Vec<_> = fs::read_dir(&c.d)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    assert_eq!(files, ["args", "cwd", "rec"]);
}
#[test] // Criterion 12.
fn nonzero_signal_and_disappeared_program_errors_name_notify() {
    let c = Case::new("errors");
    for (name, body, end) in [
        ("three", "exit 3", "exited with code 3"),
        ("term", "/bin/kill -s TERM $$", "ended by a signal"),
    ] {
        let p = c.script(name, body);
        let notifier = CommandNotifier::new(&p).unwrap();
        assert_eq!(
            notifier.notify(&n()),
            Err(failed(format!("{} {end}", p.display())))
        );
    }
    let p = c.script("gone", "exit 0");
    let notifier = CommandNotifier::new(&p).unwrap();
    fs::remove_file(&p).unwrap();
    match notifier.notify(&n()) {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "notify");
            assert!(detail.starts_with(&format!("cannot start {}: ", p.display())));
        }
        result => panic!("{result:?}"),
    }
}
#[test] // Criterion 13: timeout kills exactly the program's process group.
fn timeout_reaps_program_and_its_recorded_background_child() {
    let c = Case::new("timeout");
    let p = c.slow();
    let notifier = CommandNotifier::new(&p)
        .unwrap()
        .with_timeout(Duration::from_millis(2000));
    let start = Instant::now();
    let result = notifier.notify(&n());
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(
        result,
        Err(failed(format!(
            "{} did not end within 2000 ms; {me} killed its process group",
            p.display(),
            me = me!()
        )))
    );
    assert!(c.path("ready").exists());
    c.gone();
    let ok = c.script("ok", "exit 0");
    assert_eq!(CommandNotifier::new(&ok).unwrap().notify(&n()), Ok(()));
}
#[test] // Criterion 14: clones share stop, and the worker is always joined.
fn stop_kills_the_running_group_and_prevents_every_later_spawn() {
    let c = Case::new("stop");
    let p = c.slow();
    let notifier = CommandNotifier::new(&p)
        .unwrap()
        .with_timeout(Duration::from_secs(20));
    let n2 = notifier.clone();
    let worker = thread::spawn(move || notifier.notify(&n()));
    let deadline = Instant::now() + Duration::from_secs(5);
    while !c.path("ready").exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    let ready = c.path("ready").exists();
    let start = Instant::now();
    n2.stop();
    let result = worker.join().expect("notify thread");
    assert!(ready, "program did not become ready");
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(result, Err(failed(concat!(me!(), " is stopping"))));
    c.gone();
    fs::remove_file(c.path("ready")).unwrap();
    let start = Instant::now();
    assert_eq!(n2.notify(&n()), Err(failed(concat!(me!(), " is stopping"))));
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(!c.path("ready").exists());
}
