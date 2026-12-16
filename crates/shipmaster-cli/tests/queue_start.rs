//! Item 143: the start CLI, real queues and isolated external tools.
#![cfg(unix)]
#![allow(dead_code)]
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::symlink;
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::process::{Child, Command, ExitStatus, Output};
use std::time::{Duration, Instant};
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ONCE: &str = concat!(
    me!(),
    " queue: done (--once): every child this ",
    me!(),
    " queue started has ended"
);
const MARKER: &str = concat!(
    me!(),
    " refused: ",
    me!(),
    " queue does not run inside an agent session that ",
    me!(),
    " started\nWhy: SHIPMASTER_SESSION or ORQ_SESSION is set, and ",
    me!(),
    " sets both in every agent session it starts; a session must not start the queue or change what it runs\nNext: run ",
    me!(),
    " queue from your own shell, outside every agent session; if this shell is not one, run unset SHIPMASTER_SESSION ORQ_SESSION, then run ",
    me!(),
    " queue again\n"
);
struct Fixture {
    c: Case,
    p: PathBuf,
    q: PathBuf,
    d: PathBuf,
}
impl Fixture {
    fn new(name: &str) -> Self {
        let c = Case::new(name);
        for name in ["queues", "tmp", "hold"] {
            fs::create_dir(c.root.join(name)).unwrap();
        }
        let s = Self {
            p: c.root.join("p1"),
            q: c.root.join("queues/q.toml"),
            d: c.root.join("queues/q.toml.orq"),
            c,
        };
        s.fake("shipcraft",r#"echo "$*" >> "$d/shipcraft.calls"
n=$(basename "$PWD")
echo $$ > "$d/hold/$n.pid.tmp"
mv "$d/hold/$n.pid.tmp" "$d/hold/$n.pid"
trap 'echo "INT $n" >> "$d/signals"' INT
trap 'echo "TERM $n" >> "$d/signals"' TERM
trap 'echo "HUP $n" >> "$d/signals"' HUP
count=0
while [ -e "$d/hold/$n.hold" ]; do count=$((count+1)); [ "$count" -le 1200 ] || exit 98; sleep 0.05; done
exit 97"#);
        s.fake("gh", "echo \"$*\" >> \"$d/gh.calls\"\nexit 97");
        for name in ["codex", "claude"] {
            s.fake(name, "echo \"$0 $*\" >> \"$d/calls\"\nexit 97");
        }
        s
    }
    fn fake(&self, name: &str, body: &str) {
        let p = self.c.root.join("bin").join(name);
        fs::write(
            &p,
            format!("#!/bin/sh\nd={}\n{body}\n", quote(&self.c.root)),
        )
        .unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn project(&self, items: &[(&str, &str)]) {
        self.c.init_at(&self.p);
        for (path, body) in [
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
            self.c.write_at(&self.p, path, body);
        }
        for (id, area) in items {
            self.c.write_at(
                &self.p,
                &format!("docs/items/item-{id}-w.md"),
                &format!("# Item {id}: w\n\nArea: {area}\n"),
            );
        }
        self.c.git_ok(&self.p, &["add", "--all"]);
        self.c.git_ok(&self.p, &["commit", "-m", "baseline"]);
    }
    fn queue(&self, ids: &[&str]) {
        fs::write(
            &self.q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\nnow = {}\n",
                json!(self.p),
                json!(ids.iter().map(|i| format!("p1 {i}")).collect::<Vec<_>>())
            ),
        )
        .unwrap();
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = self.orq(&["queue"]);
        cmd.args(args);
        cmd
    }
    fn orq(&self, args: &[&str]) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env(
            "PATH",
            format!(
                "{}:{}:/usr/bin:/bin",
                self.c.root.join("bin").display(),
                self.c.root.join("tools").display()
            ),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(args);
        for key in [
            "GH_TOKEN",
            "GITHUB_TOKEN",
            "GH_ENTERPRISE_TOKEN",
            "GITHUB_ENTERPRISE_TOKEN",
            "GH_HOST",
            "GH_REPO",
            "GH_CONFIG_DIR",
        ] {
            cmd.env_remove(key);
        }
        cmd
    }
    fn run(&self, once: bool) -> Output {
        let mut cmd = self.command(&[self.q.to_str().unwrap()]);
        if once {
            cmd.arg("--once");
        }
        cmd.output().unwrap()
    }
    fn spawned(&self, tag: &str) -> Running {
        self.spawn_command(tag, self.command(&[self.q.to_str().unwrap()]))
    }
    fn spawned_once(&self, tag: &str) -> Running {
        self.spawn_command(tag, self.command(&[self.q.to_str().unwrap(), "--once"]))
    }
    fn spawned_via(&self, tag: &str, prefix: &[&str]) -> Running {
        let original = self.command(&[self.q.to_str().unwrap()]);
        let mut cmd = Command::new(prefix[0]);
        cmd.args(&prefix[1..])
            .arg(BIN)
            .args(original.get_args())
            .envs(original.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))))
            .current_dir(original.get_current_dir().unwrap())
            .stdin(std::process::Stdio::null());
        for (key, value) in original.get_envs() {
            if value.is_none() {
                cmd.env_remove(key);
            }
        }
        self.spawn_command(tag, cmd)
    }
    fn spawn_command(&self, tag: &str, mut cmd: Command) -> Running {
        let out = self.c.root.join(format!("out-{tag}"));
        let err = self.c.root.join(format!("err-{tag}"));
        let child = cmd
            .process_group(0)
            .stdout(File::create(&out).unwrap())
            .stderr(File::create(&err).unwrap())
            .spawn()
            .unwrap();
        Running { child, out, err }
    }
    fn hold_item(&self, area: &str) -> File {
        fs::create_dir_all(self.d.join("items")).unwrap();
        let p = self.d.join("items/p1-950.lock");
        fs::write(&p,format!("{}\n",json!({"v":1,"pid":4242,"project":"p1","id":"950","areas":area,"since":"2026-12-06T14:03:07.120Z"}))).unwrap();
        hold(&p)
    }
    fn idle(&self) -> String {
        format!(
            "{me} queue: done: no child runs, no item lock is held, and nothing in Now can start that this {me} queue has not started already; {me} status {} says why the others wait",
            self.q.display(),
            me = me!()
        )
    }
    fn log(&self, i: &str) -> PathBuf {
        self.d.join(format!("logs/p1-{i}.log"))
    }
    fn start(&self, i: &str, pid: u32) -> String {
        format!(
            "{me} queue: started p1 {i} (fresh), pid {pid}, log {}",
            self.log(i).display(),
            me = me!()
        )
    }
    fn end(&self, i: &str, pid: u32) -> String {
        format!(
            "{me} queue: p1 {i} ended with exit 1, pid {pid}, log {}",
            self.log(i).display(),
            me = me!()
        )
    }
    fn no_children(&self) {
        assert!(
            fs::read_dir(self.c.root.join("hold"))
                .unwrap()
                .next()
                .is_none()
        );
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Detached queues and their run children belong to this case, even on a panic.
        if regular(&self.d.join("queue.lock"))
            && let Ok(bytes) = fs::read(self.d.join("queue.lock"))
            && let Ok(value) = serde_json::from_slice::<Value>(&bytes)
            && let Some(pid) = value["pid"].as_u64()
        {
            kill_if_group(pid as u32);
        }
        if regular(&self.d.join("queue.log"))
            && let Ok(log) = fs::read_to_string(self.d.join("queue.log"))
        {
            for line in log
                .lines()
                .filter(|line| line.starts_with("shipmaster queue: started "))
            {
                kill_if_group(pid(line));
            }
        }
        // The fake tool can have its own group, separate from its orq run parent.
        if let Ok(entries) = fs::read_dir(self.c.root.join("hold")) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|e| e == "pid") {
                    drop(PidGuard { path, group: false });
                }
            }
        }
        if !std::thread::panicking() {
            assert!(
                !self.c.root.join("calls").exists(),
                "a live-facing fake was called"
            );
        }
    }
}
fn hold(path: &Path) -> File {
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    f.try_lock().unwrap();
    f
}
fn lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}
fn pid(line: &str) -> u32 {
    line.split(", pid ")
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap()
        .parse()
        .unwrap()
}
fn alive(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", "--", &pid.to_string()])
        .output()
        .unwrap()
        .status
        .success()
}
fn kill_group(pid: u32, signal: &str) {
    let _ = Command::new("/bin/kill")
        .args(["-s", signal, "--", &format!("-{pid}")])
        .output();
}
fn kill_if_group(pid: u32) {
    let Ok(out) = Command::new("/bin/ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
    else {
        eprintln!("cleanup could not inspect process group of {pid}");
        return;
    };
    if String::from_utf8_lossy(&out.stdout).trim() == pid.to_string() {
        kill_group(pid, "KILL");
    }
}
struct Running {
    child: Child,
    out: PathBuf,
    err: PathBuf,
}
impl Running {
    fn lines(&self) -> Vec<String> {
        lines(&self.out)
    }
    fn until(&mut self, what: &str, mut check: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if check() {
                return;
            }
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "queue exited before {what}: {:?}; stderr {}",
                self.lines(),
                fs::read_to_string(&self.err).unwrap()
            );
            assert!(
                Instant::now() < deadline,
                "timeout {what}: {:?}; stderr {}",
                self.lines(),
                fs::read_to_string(&self.err).unwrap()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    fn ended(&mut self) -> ExitStatus {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                return s;
            }
            assert!(
                Instant::now() < deadline,
                "queue did not exit: {:?}",
                self.lines()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if self.child.try_wait().is_ok_and(|status| status.is_none()) {
            kill_group(self.child.id(), "KILL");
        }
        for l in self
            .lines()
            .iter()
            .filter(|l| l.starts_with(concat!(me!(), " queue: started ")))
        {
            kill_group(pid(l), "KILL");
        }
        let _ = self.child.wait();
    }
}
fn refused(out: &Output, want: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(text(&out.stderr), want);
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}

impl Fixture {
    fn keep(&self, i: &str, n: u32) -> String {
        format!(
            "{me} queue: p1 {i} keeps running, pid {n}, log {}",
            self.log(i).display(),
            me = me!()
        )
    }
    fn stopped(&self, sig: &str, k: usize) -> String {
        format!(
            "{me} queue: stopped by {sig}; it starts nothing more and sends no signal to a child; children this {me} queue started still running: {k}; {me} status {} shows what still runs",
            self.q.display(),
            me = me!()
        )
    }
    fn waiting(&self, list: &str) -> String {
        format!(
            "{me} queue: waiting for item locks: {list}; {me} status {} shows their holders",
            self.q.display(),
            me = me!()
        )
    }
    fn fake_pid(&self, i: &str) -> u32 {
        read_pid(&self.c.root.join(format!("hold/item-{i}.pid")))
    }
    fn clean(&self, i: &str) {
        let log = fs::read_to_string(self.log(i)).unwrap();
        assert!(
            !log.contains(concat!(me!(), " run was interrupted"))
                && !log.contains(concat!(me!(), " got SIG")),
            "{log}"
        );
    }
    fn no_merge(&self) {
        assert_no_merge(&self.c.root.join("shipcraft.calls"));
        assert!(!self.c.root.join("gh.calls").exists());
    }
    fn hold(&self, i: &str) {
        fs::write(self.c.root.join(format!("hold/item-{i}.hold")), "").unwrap();
    }
    fn release(&self, i: &str) {
        fs::remove_file(self.c.root.join(format!("hold/item-{i}.hold"))).unwrap();
    }
}
fn assert_no_merge(path: &Path) {
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        assert!(
            !line
                .split_whitespace()
                .any(|w| w == "merge" || (w.starts_with("--") && w.contains("merge"))),
            "{line}"
        );
    }
}
fn read_pid(path: &Path) -> u32 {
    fs::read_to_string(path).unwrap().trim().parse().unwrap()
}
fn signal(pid: u32, sig: &str) {
    assert!(
        Command::new("/bin/kill")
            .args(["-s", sig, "--", &pid.to_string()])
            .status()
            .unwrap()
            .success()
    );
}
fn group_alive(pid: u32) -> bool {
    Command::new("/bin/kill")
        .args(["-s", "0", "--", &format!("-{pid}")])
        .output()
        .unwrap()
        .status
        .success()
}
fn wait_for(what: &str, mut check: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !check() {
        assert!(Instant::now() < deadline, "timeout {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}
struct PidGuard {
    path: PathBuf,
    group: bool,
}
impl Drop for PidGuard {
    fn drop(&mut self) {
        if let Ok(s) = fs::read_to_string(&self.path)
            && let Ok(pid) = s.trim().parse::<u32>()
        {
            if self.group {
                kill_group(pid, "KILL");
            } else if alive(pid) {
                kill_group(pid, "KILL");
                let _ = Command::new("/bin/kill")
                    .args(["-s", "KILL", "--", &pid.to_string()])
                    .output();
            }
        }
    }
}

impl Fixture {
    fn output(&self, mut command: Command) -> Output {
        let child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let n = child.id();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(child.wait_with_output().unwrap());
        });
        match receive.recv_timeout(Duration::from_secs(8)) {
            Ok(out) => out,
            Err(error) => {
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", &n.to_string()])
                    .output();
                panic!("start did not return with both pipes closed: {error}");
            }
        }
    }
    fn launch(&self) -> Output {
        self.output(self.orq(&["start", self.q.to_str().unwrap()]))
    }
    fn queue_pid(&self) -> u32 {
        self.holder().0
    }
    fn holder(&self) -> (u32, String) {
        let value: Value =
            serde_json::from_slice(&fs::read(self.d.join("queue.lock")).unwrap()).unwrap();
        (
            value["pid"].as_u64().unwrap() as u32,
            value["since"].as_str().unwrap().into(),
        )
    }
    fn start_line(&self) -> String {
        format!(
            "shipmaster start: starting {} queue {}\n",
            fs::canonicalize(BIN).unwrap().display(),
            self.q.display()
        )
    }
    fn started_text(&self, n: u32) -> String {
        format!(
            "shipmaster start: started shipmaster queue {}, pid {n}, log {}/queue.log\nNext: shipmaster status {} shows each item and why it waits\n",
            self.q.display(),
            self.d.display(),
            self.q.display()
        )
    }
    fn already_text(&self) -> String {
        let (n, since) = self.holder();
        let file = self.q.display();
        format!(
            "shipmaster start: a shipmaster queue already runs on {file} (pid {n}, since {since})\nNext: shipmaster status {file} shows each item and why it waits; if one says can start for over 2 minutes, read {file}.orq/queue.log and {file}.orq/logs/<project>-<id>.log, if they exist, for why it did not start, and fix that; a queue starts an item only once, so run shipmaster start {file} again once that queue has ended; if pid {n} is still that shipmaster queue (ps -p {n}), kill -INT {n} stops it (its children keep running)\n"
        )
    }
    fn failed_text(&self, why: &str) -> String {
        format!(
            "shipmaster refused: shipmaster queue {} did not start\nWhy: {why}\nNext: read {}/queue.log, fix the cause, then run shipmaster start {} again\n",
            self.q.display(),
            self.d.display(),
            self.q.display()
        )
    }
    fn wait_log(&self, text: &str) {
        wait_for(text, || {
            fs::read_to_string(self.d.join("queue.log"))
                .unwrap_or_default()
                .contains(text)
        });
    }
    fn waiting_queue(&self) {
        self.wait_log("waiting for item locks");
        assert!(alive(self.queue_pid()));
    }
    fn queue_refusal(&self, n: u32, since: &str) -> String {
        format!(
            "shipmaster refused: another shipmaster queue runs on {} (pid {n}, since {since})\nWhy: one shipmaster queue per queue file; it holds {}/queue.lock\nNext: wait for it to end, or, if pid {n} is still that shipmaster queue (ps -p {n}), stop it with kill -INT {n} (its children keep running), then run shipmaster queue again\n",
            self.q.display(),
            self.d.display()
        )
    }
}
fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

// Never read a FIFO while checking for unwanted writes. Metadata uses no access time.
#[derive(Debug, PartialEq, Eq)]
struct Snapshot(Vec<(PathBuf, u32, std::time::SystemTime, Option<Vec<u8>>)>);
fn snapshot(root: &Path) -> Snapshot {
    fn visit(
        path: &Path,
        result: &mut Vec<(PathBuf, u32, std::time::SystemTime, Option<Vec<u8>>)>,
    ) {
        let m = fs::symlink_metadata(path).unwrap();
        let bytes = if m.is_file() {
            Some(fs::read(path).unwrap())
        } else if m.file_type().is_symlink() {
            Some(
                fs::read_link(path)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            )
        } else {
            None
        };
        result.push((
            path.into(),
            m.permissions().mode(),
            m.modified().unwrap(),
            bytes,
        ));
        if m.is_dir() {
            let mut paths: Vec<_> = fs::read_dir(path)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            paths.sort();
            for path in paths {
                visit(&path, result);
            }
        }
    }
    let mut entries = Vec::new();
    visit(root, &mut entries);
    Snapshot(entries)
}
#[test]
fn start_returns_while_the_queue_runs() {
    let f = Fixture::new("143-return");
    f.project(&[]);
    f.queue(&[]);
    let _held = f.hold_item("*");
    let out = f.output(f.orq(&["start", "q.toml"]));
    ok(&out);
    f.waiting_queue();
    let n = f.queue_pid();
    assert_eq!(text(&out.stdout), f.started_text(n));
    let group = Command::new("/bin/ps")
        .args(["-o", "pgid=", "-p", &n.to_string()])
        .output()
        .unwrap();
    assert_eq!(text(&group.stdout).trim(), n.to_string());
    assert_eq!(
        fs::metadata(f.d.join("queue.log"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert!(
        fs::read_to_string(f.d.join("queue.log"))
            .unwrap()
            .starts_with(&f.start_line())
    );
}
#[test]
fn a_signal_to_the_starters_group_does_not_reach_the_queue() {
    for sig in ["HUP", "INT", "TERM"] {
        let f = Fixture::new(&format!("143-group-{sig}"));
        f.project(&[]);
        f.queue(&[]);
        let _held = f.hold_item("*");
        let base = f.orq(&[]);
        let mut shell = Command::new("/bin/sh");
        shell
            .arg("-c")
            .arg("\"$1\" start \"$2\"; echo ready; while :; do sleep 1; done")
            .arg("starter")
            .arg(BIN)
            .arg(&f.q)
            .envs(base.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))))
            .current_dir(base.get_current_dir().unwrap());
        for (key, value) in base.get_envs() {
            if value.is_none() {
                shell.env_remove(key);
            }
        }
        let mut shell = f.spawn_command("shell", shell);
        let out = shell.out.clone();
        shell.until("starter returned", || {
            fs::read_to_string(&out).unwrap().contains("ready\n")
        });
        assert!(
            text(&fs::read(&out).unwrap()).starts_with("shipmaster start: started "),
            "{}",
            fs::read_to_string(&out).unwrap()
        );
        f.waiting_queue();
        kill_group(shell.child.id(), sig);
        std::thread::sleep(Duration::from_millis(150));
        assert!(alive(f.queue_pid()));
        assert!(
            !fs::read_to_string(f.d.join("queue.log"))
                .unwrap()
                .contains("stopped by")
        );
    }
}
#[test]
fn start_beside_a_running_queue_changes_nothing() {
    for manual in [false, true] {
        let f = Fixture::new(if manual { "143-manual" } else { "143-existing" });
        f.project(&[]);
        f.queue(&[]);
        let _held = f.hold_item("*");
        let mut first = if manual {
            Some(f.spawned("manual"))
        } else {
            ok(&f.launch());
            None
        };
        if let Some(queue) = &mut first {
            let out = queue.out.clone();
            queue.until("waiting for item locks", || {
                fs::read_to_string(&out)
                    .unwrap()
                    .contains("waiting for item locks")
            });
        } else {
            f.waiting_queue();
        }
        let before = snapshot(&f.d);
        let out = f.launch();
        ok(&out);
        assert_eq!(text(&out.stdout), f.already_text());
        assert_eq!(snapshot(&f.d), before);
        if manual {
            assert!(!f.d.join("queue.log").exists());
        }
        let (n, since) = f.holder();
        refused(&f.run(false), &f.queue_refusal(n, &since));
    }
}
#[test]
fn two_starts_at_once_give_one_queue() {
    let f = Fixture::new("143-concurrent");
    f.project(&[]);
    f.queue(&[]);
    let _held = f.hold_item("*");
    let (a, b) = std::thread::scope(|s| {
        let a = s.spawn(|| f.launch());
        let b = s.spawn(|| f.launch());
        (a.join().unwrap(), b.join().unwrap())
    });
    ok(&a);
    ok(&b);
    f.waiting_queue();
    let outputs = [text(&a.stdout), text(&b.stdout)];
    assert_eq!(
        outputs
            .iter()
            .filter(|s| **s == f.started_text(f.queue_pid()))
            .count(),
        1,
        "{outputs:?}"
    );
    // L12 permits a live queue whose holder line has not been written yet.
    let unknown = format!(
        "shipmaster start: a shipmaster queue already runs on {}\n",
        f.q.display()
    );
    assert_eq!(
        outputs
            .iter()
            .filter(|s| **s == f.already_text() || s.starts_with(&unknown))
            .count(),
        1,
        "{outputs:?}"
    );
    assert_eq!(
        fs::read_to_string(f.d.join("queue.log"))
            .unwrap()
            .matches("waiting for item locks")
            .count(),
        1
    );
}
#[test]
fn the_text_of_a_dead_queue_is_not_a_running_queue() {
    let f = Fixture::new("143-dead");
    f.project(&[]);
    f.queue(&[]);
    let _held = f.hold_item("*");
    let mut old = f.spawned("old");
    let out = old.out.clone();
    old.until("old queue ready", || {
        fs::read_to_string(&out)
            .unwrap()
            .contains("waiting for item locks")
    });
    let n = old.child.id();
    signal(n, "KILL");
    old.ended();
    wait_for("old pid gone", || !alive(n));
    let out = f.launch();
    ok(&out);
    assert_ne!(f.queue_pid(), n);
    assert_eq!(text(&out.stdout), f.started_text(f.queue_pid()));
}
#[test]
fn a_queue_killed_with_its_run_alive_is_started_again() {
    let f = Fixture::new("143-live-run");
    f.project(&[("901", "a")]);
    f.queue(&["901"]);
    f.hold("901");
    let mut old = f.spawned("old");
    old.until("run ready", || f.c.root.join("hold/item-901.pid").exists());
    let fake = f.fake_pid("901");
    let child = pid(&old.lines()[0]);
    let old_pid = old.child.id();
    signal(old_pid, "KILL");
    old.ended();
    wait_for("old queue gone", || !alive(old_pid));
    assert!(alive(child) && alive(fake));
    let out = f.launch();
    ok(&out);
    assert_ne!(f.queue_pid(), old_pid);
    assert_eq!(text(&out.stdout), f.started_text(f.queue_pid()));
    f.waiting_queue();
    assert!(alive(child) && alive(fake));
    assert!(
        !fs::read_to_string(f.d.join("queue.log"))
            .unwrap()
            .contains("queue: started p1 901")
    );
    assert_eq!(
        fs::read_to_string(f.c.root.join("shipcraft.calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
}
#[test]
fn a_queue_with_nothing_to_do_did_start() {
    let f = Fixture::new("143-empty");
    f.project(&[]);
    f.queue(&[]);
    let out = f.launch();
    ok(&out);
    assert_eq!(text(&out.stdout), f.started_text(f.queue_pid()));
    f.wait_log(&f.idle());
    let log = fs::read_to_string(f.d.join("queue.log")).unwrap();
    assert!(log.starts_with(&f.start_line()));
    assert!(log.contains(&format!("{}\n", f.idle())));
}
#[test]
fn a_queue_that_is_refused_says_so_in_its_log() {
    let f = Fixture::new("143-denied");
    f.project(&[]);
    f.queue(&[]);
    fs::create_dir(&f.d).unwrap();
    fs::write(f.d.join("queue.lock"), "").unwrap();
    fs::set_permissions(f.d.join("queue.lock"), fs::Permissions::from_mode(0o400)).unwrap();
    let out = f.launch();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let log = fs::read_to_string(f.d.join("queue.log")).expect("queue refusal must reach the log");
    let ended = log
        .lines()
        .find(|l| l.starts_with("shipmaster queue: pid "))
        .unwrap();
    let n: u32 = ended.split_whitespace().nth(3).unwrap().parse().unwrap();
    refused(&out, &f.failed_text(&format!("pid {n} ended with exit 1")));
    assert!(log.starts_with(&f.start_line()));
    let queue_refusal = format!(
        "shipmaster refused: the queue lock of {} cannot be taken",
        f.q.display()
    );
    assert!(log.find(&queue_refusal).unwrap() < log.find(ended).unwrap());
    assert_eq!(
        ended,
        format!("shipmaster queue: pid {n} ended with exit 1")
    );
}
#[test]
fn unsafe_files_are_refused_and_nothing_starts() {
    for file in ["queue.lock", "queue.log", "folder"] {
        for kind in ["folder", "link", "fifo"] {
            if file == "folder" && kind != "link" {
                continue;
            }
            let f = Fixture::new(&format!("143-unsafe-{file}-{kind}"));
            f.project(&[]);
            f.queue(&[]);
            let target = f.c.root.join("target");
            fs::create_dir(&target).unwrap();
            let path = if file == "folder" {
                f.d.clone()
            } else {
                fs::create_dir(&f.d).unwrap();
                f.d.join(file)
            };
            match kind {
                "folder" => fs::create_dir(&path).unwrap(),
                "link" => symlink(&target, &path).unwrap(),
                _ => assert!(
                    Command::new("/usr/bin/mkfifo")
                        .env("HOME", &f.c.home)
                        .arg(&path)
                        .status()
                        .unwrap()
                        .success()
                ),
            }
            let before = snapshot(&f.c.root);
            let why = if file == "folder" {
                format!("{} is a symlink", f.d.display())
            } else {
                format!(
                    "cannot {} {}: not a regular file",
                    if file == "queue.lock" { "read" } else { "open" },
                    path.display()
                )
            };
            refused(&f.launch(), &f.failed_text(&why));
            assert_eq!(snapshot(&f.c.root), before);
            assert!(fs::read_dir(&target).unwrap().next().is_none());
        }
    }
}
#[test]
fn start_refuses_what_queue_refuses() {
    let f = Fixture::new("143-reader-refusals");
    f.project(&[]);
    f.queue(&[]);
    let bad = f.q.with_file_name("bad.toml");
    fs::write(&bad, "[queue\n").unwrap();
    let inside = f.p.join("q.toml");
    fs::write(&inside, fs::read(&f.q).unwrap()).unwrap();
    let notify = f.q.with_file_name("notify.toml");
    fs::write(
        &notify,
        format!(
            "{}\n[run]\nflags = [{}]\n",
            fs::read_to_string(&f.q).unwrap(),
            json!(format!(
                "--notify={}",
                f.c.root.join("missing-notify").display()
            ))
        ),
    )
    .unwrap();
    for path in [f.q.with_file_name("missing"), bad, inside, notify.clone()] {
        let before = snapshot(&f.c.root);
        let expected = f.output(f.orq(&["queue", path.to_str().unwrap()]));
        assert_eq!(expected.status.code(), Some(1));
        let actual = f.output(f.orq(&["start", path.to_str().unwrap()]));
        assert_eq!(
            (actual.status.code(), actual.stdout, actual.stderr),
            (expected.status.code(), expected.stdout, expected.stderr)
        );
        assert_eq!(snapshot(&f.c.root), before);
    }
    // A queue must not hide a broken --notify program behind "already runs".
    let _held = f.hold_item("*");
    let mut queue = f.spawned("notify");
    let out = queue.out.clone();
    queue.until("queue ready", || {
        fs::read_to_string(&out)
            .unwrap()
            .contains("waiting for item locks")
    });
    let body = fs::read_to_string(&notify).unwrap();
    fs::write(&f.q, body).unwrap();
    let before = snapshot(&f.d);
    let expected = f.run(false);
    let actual = f.launch();
    assert_eq!(
        (actual.status.code(), actual.stdout, actual.stderr),
        (expected.status.code(), expected.stdout, expected.stderr)
    );
    assert_eq!(snapshot(&f.d), before);
}
#[test]
fn start_refuses_inside_an_agent_session() {
    let f = Fixture::new("143-session");
    f.project(&[]);
    f.queue(&[]);
    let expected = MARKER.replace("shipmaster queue", "shipmaster start");
    for marker in ["SHIPMASTER_SESSION", "ORQ_SESSION"] {
        for value in ["x", ""] {
            for file in [&f.q, &f.q.with_file_name("missing")] {
                let before = snapshot(&f.c.root);
                let mut cmd = f.orq(&["start", file.to_str().unwrap()]);
                cmd.env(marker, value);
                refused(&f.output(cmd), &expected);
                assert_eq!(snapshot(&f.c.root), before);
            }
            let mut cmd = f.orq(&["start", "--json"]);
            cmd.env(marker, value);
            start_usage(&f.output(cmd));
        }
    }
}
fn start_usage(out: &Output) {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        "shipmaster: usage: shipmaster start <file>\n"
    );
}
#[test]
fn start_has_one_usage() {
    let f = Fixture::new("143-usage");
    for args in [
        vec!["start"],
        vec!["start", "a", "b"],
        vec!["start", "a", "--once"],
        vec!["start", "--json"],
    ] {
        start_usage(&f.output(f.orq(&args)));
    }
    let mut flag = f.orq(&["start"]);
    flag.arg(std::ffi::OsString::from_vec(vec![b'-', 0xff]));
    start_usage(&f.output(flag));
    let bad = std::ffi::OsString::from_vec(vec![b'x', 0xff]);
    let mut start = f.orq(&["start"]);
    start.arg(&bad);
    let actual = f.output(start);
    let mut queue = f.orq(&["queue"]);
    queue.arg(&bad);
    let expected = f.output(queue);
    assert_eq!(actual.status.code(), Some(1));
    assert_eq!(
        (actual.stdout, actual.stderr),
        (expected.stdout, expected.stderr)
    );
}
#[test]
fn a_started_queue_is_in_the_list() {
    let f = Fixture::new("143-list");
    f.project(&[]);
    f.queue(&[]);
    let _held = f.hold_item("*");
    ok(&f.launch());
    f.waiting_queue();
    let list = f.c.home.join(".shipmaster/queues");
    assert_eq!(
        fs::read_to_string(&list).unwrap(),
        format!("{}\n", f.q.display())
    );
    ok(&f.launch());
    assert_eq!(
        fs::read_to_string(&list).unwrap(),
        format!("{}\n", f.q.display())
    );
    let mut found = f.orq(&["status"]);
    found.current_dir(&f.p);
    let found = f.output(found);
    let explicit = f.output(f.orq(&["status", f.q.to_str().unwrap()]));
    ok(&found);
    ok(&explicit);
    assert_eq!(found.stdout, explicit.stdout);
}
#[test]
fn a_second_queue_typed_by_hand_is_refused_as_today() {
    let f = Fixture::new("143-control");
    f.project(&[("901", "a")]);
    f.queue(&["901"]);
    f.hold("901");
    let mut first = f.spawned_once("first");
    first.until("run alive", || f.c.root.join("hold/item-901.pid").exists());
    let (n, since) = f.holder();
    assert_eq!(n, first.child.id());
    for once in [false, true] {
        refused(&f.run(once), &f.queue_refusal(n, &since));
    }
    assert!(alive(f.fake_pid("901")));
}
