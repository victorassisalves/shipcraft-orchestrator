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
#[test]
fn interrupt_leaves_children_alive_and_restart_adopts_them() {
    let f = Fixture::new("032-int");
    f.project(&[("901", "a"), ("902", "b"), ("903", "c")]);
    f.queue(&["901", "902", "903"]);
    for i in ["901", "902", "903"] {
        f.hold(i);
    }
    let mut q = f.spawned("1");
    let out = q.out.clone();
    q.until("two children", || {
        lines(&out).len() == 2
            && f.c.root.join("hold/item-901.pid").exists()
            && f.c.root.join("hold/item-902.pid").exists()
    });
    let ls = q.lines();
    let (n1, n2) = (pid(&ls[0]), pid(&ls[1]));
    assert_eq!(ls, [f.start("901", n1), f.start("902", n2)]);
    kill_group(q.child.id(), "INT");
    assert_eq!(q.ended().code(), Some(130));
    assert_eq!(
        q.lines(),
        [
            f.start("901", n1),
            f.start("902", n2),
            f.keep("901", n1),
            f.keep("902", n2),
            f.stopped("SIGINT", 2)
        ]
    );
    assert!(fs::read_to_string(&q.err).unwrap().is_empty());
    std::thread::sleep(Duration::from_millis(500));
    for n in [n1, n2, f.fake_pid("901"), f.fake_pid("902")] {
        assert!(alive(n));
    }
    assert!(!f.c.root.join("signals").exists());
    let mut q2 = f.spawned_once("2");
    assert_eq!(q2.ended().code(), Some(0));
    assert_eq!(q2.lines(), [ONCE]);
    assert!(fs::read_to_string(&q2.err).unwrap().is_empty());
    let mut q3 = f.spawned("3");
    let out = q3.out.clone();
    q3.until("adopted locks", || {
        lines(&out) == [f.waiting("p1/901, p1/902")]
    });
    signal(q3.child.id(), "TERM");
    assert_eq!(q3.ended().code(), Some(143));
    assert_eq!(
        q3.lines(),
        [f.waiting("p1/901, p1/902"), f.stopped("SIGTERM", 0)]
    );
    assert!(alive(n1) && alive(n2));
    f.release("901");
    f.release("902");
    wait_for("children exit", || !alive(n1) && !alive(n2));
    f.clean("901");
    f.clean("902");
    assert!(!f.c.root.join("hold/item-903.pid").exists());
    assert!(!f.c.root.join("signals").exists());
    f.no_merge();
}
#[test]
fn default_hangup_stops_queue_alone_without_touching_child() {
    let f = Fixture::new("032-hup");
    f.project(&[("901", "a")]);
    f.queue(&["901"]);
    f.hold("901");
    let mut q = f.spawned_via(
        "1",
        &[
            "/usr/bin/perl",
            "-e",
            "$SIG{HUP}=\"DEFAULT\"; exec @ARGV or exit 127",
        ],
    );
    let out = q.out.clone();
    q.until("child", || {
        lines(&out).len() == 1 && f.c.root.join("hold/item-901.pid").exists()
    });
    let n = pid(&q.lines()[0]);
    signal(q.child.id(), "HUP");
    assert_eq!(q.ended().code(), Some(129));
    assert_eq!(
        q.lines(),
        [f.start("901", n), f.keep("901", n), f.stopped("SIGHUP", 1)]
    );
    assert!(fs::read_to_string(&q.err).unwrap().is_empty());
    std::thread::sleep(Duration::from_millis(500));
    assert!(alive(n) && alive(f.fake_pid("901")));
    f.release("901");
    wait_for("child exit", || !alive(n));
    f.clean("901");
    assert!(!f.c.root.join("signals").exists());
    f.no_merge();
}
#[test]
fn nohup_ignores_hangup_but_interrupt_still_stops() {
    let f = Fixture::new("032-nohup");
    f.project(&[("901", "a")]);
    f.queue(&["901"]);
    f.hold("901");
    let mut q = f.spawned_via("1", &["/usr/bin/nohup"]);
    let out = q.out.clone();
    q.until("child", || {
        lines(&out).len() == 1 && f.c.root.join("hold/item-901.pid").exists()
    });
    let n = pid(&q.lines()[0]);
    signal(q.child.id(), "HUP");
    std::thread::sleep(Duration::from_secs(1));
    assert!(q.child.try_wait().unwrap().is_none());
    assert_eq!(q.lines(), [f.start("901", n)]);
    signal(q.child.id(), "INT");
    assert_eq!(q.ended().code(), Some(130));
    assert_eq!(
        q.lines(),
        [f.start("901", n), f.keep("901", n), f.stopped("SIGINT", 1)]
    );
    assert!(fs::read_to_string(&q.err).unwrap().is_empty());
    assert!(alive(n));
    f.release("901");
    wait_for("child exit", || !alive(n));
    f.clean("901");
    assert!(!f.c.root.join("signals").exists());
    f.no_merge();
}
#[test]
fn second_signal_exits_immediately_while_gather_is_blocked() {
    let f = Fixture::new("032-second");
    f.project(&[("901", "a")]);
    f.queue(&["901"]);
    f.fake("git",&format!(r#"if [ -e "$d/hold/gather.hold" ] && [ ! -e "$d/hold/gather.pid" ]; then
 echo $$ > "$d/hold/gather.pid.tmp"; mv "$d/hold/gather.pid.tmp" "$d/hold/gather.pid"
 count=0; while [ -e "$d/hold/gather.hold" ]; do count=$((count+1)); [ "$count" -le 1200 ] || exit 98; sleep 0.05; done
fi
exec {} "$@""#,quote(&f.c.git_program)));
    let hold = f.c.root.join("hold/gather.hold");
    let p = f.c.root.join("hold/gather.pid");
    fs::write(&hold, "").unwrap();
    let _guard = PidGuard {
        path: p.clone(),
        group: false,
    };
    let mut q = f.spawned("1");
    q.until("blocked gather", || p.exists());
    signal(q.child.id(), "INT");
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        q.child.try_wait().unwrap().is_none(),
        "first signal must wait for gather"
    );
    signal(q.child.id(), "TERM");
    assert_eq!(q.ended().code(), Some(143));
    assert!(q.lines().is_empty());
    assert!(fs::read_to_string(&q.err).unwrap().is_empty());
    fs::remove_file(hold).unwrap();
    wait_for("gather exit", || !alive(read_pid(&p)));
    assert!(!f.c.root.join("hold/item-901.pid").exists());
    f.no_merge();
}
