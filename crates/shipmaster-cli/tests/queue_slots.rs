//! Item 032: real queues and children, isolated fake outside tools.
#![allow(dead_code)]
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::json;
use std::fs::{self, File, OpenOptions};
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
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
fn slots_fixture() -> Fixture {
    let f = Fixture::new("032-slots");
    for name in ["p1", "p2"] {
        let p = f.c.root.join(name);
        f.c.init_at(&p);
        for (path, s) in [
            (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
            (
                ".shipcraft/briefs/red.md",
                include_str!("fixtures/brief-red.md"),
            ),
            (
                ".shipcraft/briefs/green.md",
                include_str!("fixtures/brief-green.md"),
            ),
            (
                "docs/items/item-901-readme-word.md",
                include_str!("fixtures/item-901-readme-word.md"),
            ),
            ("README.md", "teh word\n"),
            (".gitignore", "ignored/\n"),
        ] {
            f.c.write_at(&p, path, s);
        }
        f.c.git_ok(&p, &["add", "--all"]);
        f.c.git_ok(&p, &["commit", "-m", "baseline"]);
    }
    fs::write(&f.q,format!("[limits]\nsessions = 1\nrunners = 1\n[projects.p1]\npath = {}\n[projects.p2]\npath = {}\n[queue]\nnow = [\"p1 901\", \"p2 901\"]\n",json!(f.p),json!(f.c.root.join("p2")))).unwrap();
    let guard = format!(
        r#"root={}
t=$(git rev-parse --show-toplevel) || exit 97
case "$t" in "$root/p1"|"$root/p1.orq/item-901") n=p1;; "$root/p2"|"$root/p2.orq/item-901") n=p2;; *) exit 97;; esac
"#,
        quote(&f.c.root)
    );
    f.fake("claude",&format!(r#"{guard}
echo "$*" >> "$root/claude-$n.calls"
case "$*" in *'You are the MECHANICAL session.'*) ;; *) exit 97;; esac
echo $$ > "$root/pid-$n"
echo "start $n" >> "$root/events"
count=0; while [ -e "$root/hold-$n" ]; do count=$((count+1)); [ "$count" -le 1200 ] || exit 97; sleep 0.05; done
printf 'the word\n' > README.md
git add --all || exit 97
git commit -q -m 'docs: fix a word in the README' || exit 97
echo "end $n" >> "$root/events"
/bin/cat {}"#,quote(&fixture("claude-green-result.json"))));
    f.fake("shipcraft",&format!("{guard}echo \"$*\" >> \"$root/shipcraft-$n.calls\"\ncase \"$1\" in status) /bin/cat {} ;; *) exit 97;; esac",quote(&fixture("status.txt"))));
    for name in ["codex", "gh"] {
        f.fake(
            name,
            &format!("echo \"$*\" >> \"$d/{name}.calls\"\nexit 97"),
        );
    }
    f
}
fn project_log(f: &Fixture, p: &str) -> PathBuf {
    f.d.join(format!("logs/{p}-901.log"))
}
#[test]
fn killed_runner_keeps_session_slot_until_surviving_session_group_ends() {
    let f = slots_fixture();
    for p in ["p1", "p2"] {
        fs::write(f.c.root.join(format!("hold-{p}")), "").unwrap();
    }
    let _a = PidGuard {
        path: f.c.root.join("pid-p1"),
        group: true,
    };
    let _b = PidGuard {
        path: f.c.root.join("pid-p2"),
        group: true,
    };
    let mut q = f.spawned("1");
    let events = f.c.root.join("events");
    q.until("first session", || {
        events.exists() && !lines(&events).is_empty()
    });
    let ev = lines(&events);
    let x = ev[0].strip_prefix("start ").unwrap();
    let y = if x == "p1" { "p2" } else { "p1" };
    let ls = q.lines();
    assert_eq!(ls.len(), 2);
    let (n1, n2) = (pid(&ls[0]), pid(&ls[1]));
    assert_eq!(
        ls,
        [
            format!(
                "{me} queue: started p1 901 (fresh), pid {n1}, log {}",
                project_log(&f, "p1").display(),
                me = me!()
            ),
            format!(
                "{me} queue: started p2 901 (fresh), pid {n2}, log {}",
                project_log(&f, "p2").display(),
                me = me!()
            )
        ]
    );
    let nx = if x == "p1" { n1 } else { n2 };
    let a = read_pid(&f.c.root.join(format!("pid-{x}")));
    let wl = format!(
        "{me}: no free session slot in {} (limit 1); {me} run waits and tries again every 5 s",
        f.q.display(),
        me = me!()
    );
    q.until("second runner waiting", || {
        fs::read_to_string(project_log(&f, y))
            .unwrap_or_default()
            .lines()
            .any(|l| l == wl)
    });
    kill_group(nx, "KILL");
    let out = q.out.clone();
    let end = format!(
        "{me} queue: {x} 901 ended with signal 9, pid {nx}, log {}",
        project_log(&f, x).display(),
        me = me!()
    );
    q.until("runner end", || {
        let ls = lines(&out);
        ls.len() == 3 && ls[2] == end
    });
    assert!(group_alive(a));
    let deadline = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline {
        assert!(!lines(&events).contains(&format!("start {y}")));
        std::thread::sleep(Duration::from_millis(50));
    }
    fs::remove_file(f.c.root.join(format!("hold-{x}"))).unwrap();
    q.until("first session group exit", || !group_alive(a));
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if lines(&events).contains(&format!("start {y}")) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "second session did not acquire freed slot"
        );
        assert!(q.child.try_wait().unwrap().is_none());
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        lines(&events)
            .iter()
            .filter(|l| **l == format!("start {y}"))
            .count(),
        1
    );
    assert_eq!(q.lines(), [ls[0].clone(), ls[1].clone(), end]);
    for p in ["p1", "p2"] {
        assert_no_merge(&f.c.root.join(format!("shipcraft-{p}.calls")));
    }
    assert!(!f.c.root.join("gh.calls").exists());
    assert!(!f.c.root.join("codex.calls").exists());
}
