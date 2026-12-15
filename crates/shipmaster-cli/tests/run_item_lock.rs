//! Item 027: real binary and item locks; isolated queue fakes copied from item 026.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_core::Timestamp;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::os::unix::{fs::PermissionsExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const POLL: Duration = Duration::from_millis(50);
const BRANCH: &str = "item/901-readme-word";
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
struct QueueCase {
    c: Case,
    p1: PathBuf,
    p2: PathBuf,
    q: PathBuf,
    folder: PathBuf,
}
impl QueueCase {
    fn new(name: &str, sessions: u32, runners: u32) -> Self {
        let c = Case::new(name);
        let p1 = c.root.join("p1");
        let p2 = c.root.join("p2");
        fs::create_dir(c.root.join("queues")).unwrap();
        fs::create_dir(c.root.join("tmp")).unwrap();
        let q = c.root.join("queues/q.toml");
        let folder = c.root.join("queues/q.toml.orq");
        let s = Self {
            c,
            p1,
            p2,
            q,
            folder,
        };
        s.project(&s.p1);
        s.project(&s.p2);
        s.queue(sessions, runners, &[("p1", &s.p1), ("p2", &s.p2)]);
        s.fakes();
        s
    }
    fn project(&self, p: &Path) {
        self.c.init_at(p);
        for (name, content) in [
            (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
            (
                "docs/items/item-901-readme-word.md",
                include_str!("fixtures/item-901-readme-word.md"),
            ),
            (
                ".shipcraft/briefs/red.md",
                include_str!("fixtures/brief-red.md"),
            ),
            (
                ".shipcraft/briefs/green.md",
                include_str!("fixtures/brief-green.md"),
            ),
            ("README.md", "teh word\n"),
            (".gitignore", "ignored/\n"),
        ] {
            self.c.write_at(p, name, content);
        }
        self.c.git_ok(p, &["add", "--all"]);
        self.c.git_ok(p, &["commit", "-m", "baseline"]);
    }
    fn queue(&self, sessions: u32, runners: u32, projects: &[(&str, &Path)]) {
        let mut data = format!("[limits]\nsessions = {sessions}\nrunners = {runners}\n");
        for (name, path) in projects {
            data.push_str(&format!(
                "[projects.{name}]\npath = {}\n",
                serde_json::to_string(path.to_str().unwrap()).unwrap()
            ));
        }
        fs::write(&self.q, data).unwrap();
    }
    fn flag(&self) -> String {
        format!("--queue={}", self.q.display())
    }
    fn command(&self, p: &Path, item: &str) -> Command {
        let mut cmd = self.c.clean_command(Path::new(BIN), p);
        cmd.env(
            "PATH",
            format!(
                "{}:{}",
                self.c.root.join("bin").display(),
                self.c.root.join("tools").display()
            ),
        )
        .env("TMPDIR", self.c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(["run", p.to_str().unwrap(), item]);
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
    fn script(&self, name: &str, body: &str) {
        let path = self.c.root.join("bin").join(name);
        // Both main checkouts and the one worktree created by these tests are allowed.
        let prefix = format!(
            r#"#!/bin/sh
root={}
project=$(git rev-parse --show-toplevel) || exit 97
case "$project" in "$root/p1"|"$root/p2"|"$root/p1.orq/item-901") ;; *) exit 97;; esac
n=${{project##*/}}
calls="$root/calls-$n"
/bin/mkdir -p "$calls" || exit 97
printf '%s\n' "$@" >> "$calls/{}.calls"
"#,
            quote(&self.c.root),
            name
        );
        fs::write(&path, format!("{prefix}{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn hold_script(pr: bool) -> &'static str {
        if pr {
            r#"printf '%s\n' "$$" > "$root/pid-pr-$n"
printf 'pr-start %s\n' "$n" >> "$root/events"
i=0
while [ -f "$root/hold-pr-$n" ]; do
 [ "$i" -lt 1200 ] || exit 97
 /bin/sleep 0.05; i=$((i+1))
done
printf 'pr-end %s\n' "$n" >> "$root/events"
"#
        } else {
            r#"printf '%s\n' "$$" > "$root/pid-$n"
printf '%s\n' "$$" > "$root/pid-run-$ORQ_ITEM_LOCK_TEST_RUN"
printf 'start %s\n' "$n" >> "$root/events"
i=0
while [ -f "$root/hold-$n" ]; do
 [ "$i" -lt 1200 ] || exit 97
 /bin/sleep 0.05; i=$((i+1))
done
"#
        }
    }
    fn fakes(&self) {
        self.script("codex", "exit 97");
        self.script(
            "claude",
            &format!(
                r#"case "$*" in *'You are the MECHANICAL session.'*) ;; *) exit 97;; esac
{}
printf 'the word\n' > README.md
git add --all || exit 97
git commit -q -m 'docs: fix a word in the README' || exit 97
printf 'end %s\n' "$n" >> "$root/events"
/bin/cat {}
"#,
                Self::hold_script(false),
                quote(&fixture("claude-green-result.json"))
            ),
        );
        self.script(
            "shipcraft",
            &format!(
                r#"case "$1" in
status) /bin/cat {} ;;
pr)
 [ "$#" = 5 ] && [ "$2" = --title ] && [ "$4" = --body ] || exit 97
 case "$5" in /*) ;; *) exit 97;; esac
 case "$5" in "$project"/*) exit 97;; esac
 [ -f "$5" ] || exit 97
 /bin/cp "$5" "$calls/pr-body.txt" || exit 97
 {}
 /bin/cat {} ;;
*) exit 97;;
esac
"#,
                quote(&fixture("status.txt")),
                Self::hold_script(true),
                quote(&fixture("shipcraft-pr-approve.txt"))
            ),
        );
        self.script(
            "gh",
            &format!(
                r#"head=$(git rev-parse HEAD) || exit 97
case "$1:$2" in
pr:view)
 [ "$#" = 5 ] && [ "$4" = --json ] && [ "$5" = number,state,headRefOid,mergeCommit,url ] || exit 97
 printf 'view\n' >> "$calls/gh.views"
 count=$(( $(/usr/bin/wc -l < "$calls/gh.views") ))
 case "$count" in
  1) [ "$3" = '{BRANCH}' ] || exit 97; /usr/bin/sed "s/{H}/$head/g" {} ;;
  2) [ "$3" = 13 ] || exit 97; /usr/bin/sed "s/{H}/$head/g" {} ;;
  *) exit 97;;
 esac ;;
api:*)
 [ "$#" = 2 ] && [ "$2" = "repos/{{owner}}/{{repo}}/commits/$head/status?per_page=100" ] || exit 97
 /usr/bin/sed "s/{H}/$head/g;s/{D}/$head/g" {} ;;
*) exit 97;;
esac
"#,
                quote(&fixture("pr-view-13-open-made.json")),
                quote(&fixture("pr-view-13-merged.json")),
                quote(&fixture("status-68d2538-success.json"))
            ),
        );
    }
    fn hold(&self, name: &str) {
        fs::write(self.c.root.join(format!("hold-{name}")), "").unwrap();
    }
    fn release(&self, name: &str) {
        fs::remove_file(self.c.root.join(format!("hold-{name}"))).unwrap();
    }
    fn events(&self) -> String {
        read(&self.c.root.join("events"))
    }
    fn no_run(&self, p: &Path) {
        assert!(!p.join(".git/orq").exists());
        assert!(
            !self
                .c
                .root
                .join(format!(
                    "calls-{}",
                    p.file_name().unwrap().to_str().unwrap()
                ))
                .exists()
        );
    }
}
fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
fn kill(signal: &str, pid: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-s", signal, "--", pid])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}
struct Run<'a> {
    q: &'a QueueCase,
    child: Child,
    out: PathBuf,
    err: PathBuf,
    reaped: bool,
    name: String,
}
impl<'a> Run<'a> {
    fn start(q: &'a QueueCase, p: &Path, flags: &[&str], name: &str) -> Self {
        let out = q.c.root.join(format!("stdout-{name}"));
        let err = q.c.root.join(format!("stderr-{name}"));
        let child = q
            .command(p, "901")
            .env("ORQ_ITEM_LOCK_TEST_RUN", name)
            .args(flags)
            .stdout(File::create(&out).unwrap())
            .stderr(File::create(&err).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            q,
            child,
            out,
            err,
            reaped: false,
            name: name.into(),
        }
    }
    fn stdout(&self) -> String {
        read(&self.out)
    }
    fn diagnostic(&self) -> String {
        format!("stdout:\n{}\nstderr:\n{}", self.stdout(), read(&self.err))
    }
    fn running(&mut self, label: &str) {
        if let Some(status) = self.child.try_wait().unwrap() {
            self.reaped = true;
            panic!(
                "{label}: {me} exited early {status}: {}",
                self.diagnostic(),
                me = me!()
            );
        }
    }
    fn once(&mut self, label: &str, condition: impl Fn() -> bool) {
        self.within(label, Duration::from_secs(30), condition);
    }
    fn within(&mut self, label: &str, timeout: Duration, condition: impl Fn() -> bool) {
        let deadline = Instant::now() + timeout;
        loop {
            self.running(label);
            if condition() {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "{label}: deadline: {}",
                self.diagnostic()
            );
            thread::sleep(POLL);
        }
    }
    fn event(&mut self, event: &str) {
        let path = self.q.c.root.join("events");
        self.once(event, || read(&path).lines().any(|l| l == event));
    }
    fn finish(&mut self, code: Option<i32>, seconds: u64) {
        self.finish_raw(code, seconds);
        if code == Some(0) {
            assert_eq!(
                self.stdout().lines().last(),
                Some(concat!(me!(), ": done: item 901"))
            );
        }
    }
    fn finish_raw(&mut self, code: Option<i32>, seconds: u64) {
        let deadline = Instant::now() + Duration::from_secs(seconds);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.reaped = true;
                assert_eq!(status.code(), code, "{}", self.diagnostic());
                break;
            }
            assert!(
                Instant::now() < deadline,
                "exit deadline: {}",
                self.diagnostic()
            );
            thread::sleep(POLL);
        }
        if code == Some(0) {
            assert!(read(&self.err).is_empty(), "{}", self.diagnostic());
        }
    }
    fn signal(&mut self, signal: &str) {
        self.running(signal);
        assert!(kill(signal, &self.child.id().to_string()));
    }
}
impl Drop for Run<'_> {
    fn drop(&mut self) {
        // The agent has its own group; shipcraft pr inherits the orq group.
        let path = self.q.c.root.join(format!("pid-run-{}", self.name));
        if let Ok(pid) = read(&path).trim().parse::<u32>() {
            kill("KILL", &format!("-{pid}"));
        }
        // Even an already reaped orq may have left a fake shipcraft child in its group.
        kill("KILL", &format!("-{}", self.child.id()));
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
fn t0() -> Timestamp {
    Timestamp::from_unix_millis(1796565787120)
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}
fn line(pid: u32, p: &str, i: &str, a: &str, t: Timestamp) -> String {
    format!(
        "{}\n",
        json!({"v":1,"pid":pid,"project":p,"id":i,"areas":a,"since":t.to_string()})
    )
}
fn lock_text(path: &Path) -> (u32, String, String, String, Timestamp) {
    let bytes = fs::read(path).expect("queue run wrote its item lock");
    assert_eq!(bytes.first(), Some(&b'{'));
    assert_eq!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    assert!(!bytes.contains(&b'\r'));
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    let mut keys: Vec<_> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["areas", "id", "pid", "project", "since", "v"]);
    assert_eq!(v["v"], 1);
    (
        v["pid"].as_u64().unwrap().try_into().unwrap(),
        v["project"].as_str().unwrap().into(),
        v["id"].as_str().unwrap().into(),
        v["areas"].as_str().unwrap().into(),
        Timestamp::parse(v["since"].as_str().unwrap()).expect("valid holder time"),
    )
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
fn read_lock(path: &Path) -> File {
    let f = File::open(path).unwrap();
    f.try_lock_shared().unwrap();
    f
}
fn free(path: &Path) {
    drop(hold(path));
}
fn taken(path: &Path) {
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    assert!(matches!(f.try_lock(), Err(TryLockError::WouldBlock)));
}
fn area(q: &QueueCase, text: &str) {
    let p = q.p1.join("docs/items/item-901-readme-word.md");
    let old = fs::read_to_string(&p).unwrap();
    assert!(old.contains("Lane: mechanical"));
    fs::write(
        p,
        old.replace("Lane: mechanical", &format!("Lane: mechanical\n{text}")),
    )
    .unwrap();
}
fn commit(q: &QueueCase) {
    q.c.git_ok(&q.p1, &["add", "--all"]);
    q.c.git_ok(&q.p1, &["commit", "-m", "area"]);
}
fn lock_path(q: &QueueCase) -> PathBuf {
    q.folder.join("items/p1-901.lock")
}
fn check_holder(path: &Path, pid: u32, a: &str) -> Timestamp {
    let (p, project, id, areas, since) = lock_text(path);
    assert_eq!(
        (p, project.as_str(), id.as_str(), areas.as_str()),
        (pid, "p1", "901", a)
    );
    since
}
fn held_refusal(path: &Path, pid: u32, since: Timestamp) -> String {
    format!(
        "{me} refused: another {me} run holds item 901 of project p1 (pid {pid}, since {since})\nWhy: one {me} run --queue per item; it holds the item lock {}\nNext: wait for that run to end, or, if pid {pid} is still that {me} run (ps -p {pid}), stop it with kill -INT {pid} (it stops its session and records the attempt as interrupted), then run {me} run again\n",
        path.display(),
        me = me!()
    )
}
fn no_slots_under(path: &Path, forbidden: impl Fn(&str) -> bool + Copy) {
    for e in fs::read_dir(path).unwrap() {
        let p = e.unwrap().path();
        assert!(
            !forbidden(p.file_name().unwrap().to_str().unwrap()),
            "unexpected slot {}",
            p.display()
        );
        if p.is_dir() {
            no_slots_under(&p, forbidden);
        }
    }
}

#[test] // AC 15
fn queue_run_holds_item_through_agent_and_pr_and_keeps_text_on_exit() {
    let q = QueueCase::new("item-lock-life", 1, 1);
    area(&q, "Area: Slots, cli");
    commit(&q);
    q.hold("p1");
    q.hold("pr-p1");
    let flag = q.flag();
    let t = now();
    let mut a = Run::start(&q, &q.p1, &[&flag], "p1");
    a.event("start p1");
    let l = lock_path(&q);
    assert_eq!(
        fs::metadata(q.folder.join("items"))
            .expect("item lock folder")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    let since = check_holder(&l, a.child.id(), "cli,slots");
    assert!(t <= since.unix_millis() && since.unix_millis() <= now());
    taken(&l);
    let b = fs::read(&l).unwrap();
    q.release("p1");
    a.event("pr-start p1");
    taken(&l);
    assert_eq!(fs::read(&l).unwrap(), b);
    q.release("pr-p1");
    a.finish(Some(0), 60);
    assert_eq!(fs::read(&l).unwrap(), b);
    free(&l);
    let names: Vec<_> = fs::read_dir(q.folder.join("items"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["p1-901.lock"]);
}
#[test] // AC 16
fn second_queue_run_refuses_before_any_step_and_names_first_pid() {
    let q = QueueCase::new("item-lock-second", 2, 1);
    q.hold("p1");
    let flag = q.flag();
    let mut a = Run::start(&q, &q.p1, &[&flag], "p1");
    a.event("start p1");
    let l = lock_path(&q);
    let since = check_holder(&l, a.child.id(), "*");
    let bytes = fs::read(&l).unwrap();
    let journal = q.p1.join(".git/orq/journal.jsonl");
    let j = fs::read(&journal).unwrap();
    let mut b = Run::start(&q, &q.p1, &[&flag], "p1-b");
    b.finish(Some(1), 30);
    assert!(b.stdout().is_empty());
    assert_eq!(read(&b.err), held_refusal(&l, a.child.id(), since));
    assert_eq!(q.events(), "start p1\n");
    assert_eq!(fs::read(&journal).unwrap(), j);
    assert_eq!(fs::read(&l).unwrap(), bytes);
    no_slots_under(&q.folder, |n| {
        matches!(n, "session-2.lock" | "runner-1.lock")
    });
    q.release("p1");
    a.finish(Some(0), 60);
}
#[test] // AC 17
fn worktree_resume_uses_its_areas_despite_uncommitted_main_edit() {
    let q = QueueCase::new("item-lock-resume", 1, 1);
    area(&q, "Area: b, cli");
    commit(&q);
    let l = lock_path(&q);
    fs::create_dir_all(l.parent().unwrap()).unwrap();
    fs::write(
        &l,
        line(4242, "p1", "901", "a,zzzzzzzzzzzzzzzzzzzzzzzzzzzzzz", t0()),
    )
    .unwrap();
    q.hold("item-901");
    let flag = q.flag();
    let mut a = Run::start(&q, &q.p1, &["--worktree", &flag], "item-901");
    a.event("start item-901");
    check_holder(&l, a.child.id(), "b,cli");
    taken(&l);
    let bytes = fs::read(&l).unwrap();
    let w = q.c.root.join("p1.orq/item-901");
    let git_dir =
        PathBuf::from(q.c.git_ok(&w, &["rev-parse", "--path-format=absolute", "--git-dir"]));
    a.once("worktree session record", || {
        !read(&git_dir.join("orq/session.json")).is_empty()
    });
    let pid: u32 = read(&q.c.root.join("pid-item-901")).trim().parse().unwrap();
    a.signal("INT");
    a.finish(Some(130), 10);
    assert!(read(&a.err).starts_with(concat!(me!(), " refused: ", me!(), " run was interrupted")));
    let deadline = Instant::now() + Duration::from_secs(10);
    while kill("0", &format!("-{pid}")) {
        assert!(Instant::now() < deadline, "session group still lives");
        thread::sleep(POLL);
    }
    assert!(w.is_dir());
    assert_eq!(fs::read(&l).unwrap(), bytes);
    free(&l);
    let item = q.p1.join("docs/items/item-901-readme-word.md");
    fs::write(&item, read(&item).replace("Area: b, cli", "Area: c")).unwrap();
    let mut b = Run::start(&q, &q.p1, &["--worktree", &flag], "item-901-b");
    b.once("second worktree session", || {
        q.events()
            .lines()
            .filter(|l| *l == "start item-901")
            .count()
            == 2
    });
    check_holder(&l, b.child.id(), "b,cli");
    taken(&l);
    let bytes2 = fs::read(&l).unwrap();
    q.release("item-901");
    b.finish_raw(Some(0), 60);
    assert_eq!(
        b.stdout().lines().last(),
        Some(
            format!(
                "{me}: worktree {} removed; {BRANCH} stays",
                w.display(),
                me = me!()
            )
            .as_str()
        )
    );
    assert_eq!(fs::read(&l).unwrap(), bytes2);
    free(&l);
}
#[test] // AC 18, control
fn no_queue_dry_run_and_notify_refusal_create_no_item_lock() {
    let q = QueueCase::new("item-lock-none", 1, 1);
    let mut a = Run::start(&q, &q.p1, &[], "none");
    a.finish(Some(0), 60);
    assert!(!q.folder.exists());
    let q = QueueCase::new("item-lock-dry", 1, 1);
    let flag = q.flag();
    let mut a = Run::start(&q, &q.p1, &["--dry-run", &flag], "dry");
    a.finish_raw(Some(0), 30);
    assert!(!q.folder.exists());
    let q = QueueCase::new("item-lock-notify", 1, 1);
    let flag = q.flag();
    let mut a = Run::start(&q, &q.p1, &[&flag, "--notify=/nonexistent"], "notify");
    a.finish(Some(1), 30);
    assert!(a.stdout().is_empty());
    assert!(read(&a.err).lines().next().unwrap().starts_with(concat!(
        me!(),
        " refused: --notify names no program ",
        me!(),
        " can run"
    )));
    assert!(q.folder.is_dir());
    assert!(!q.folder.join("items").exists());
    q.no_run(&q.p1);
}
#[test] // AC 19 (a)-(d)
fn held_unknown_and_reader_locks_refuse_before_side_effects_then_free_lock_runs() {
    let q = QueueCase::new("item-lock-refusals", 1, 1);
    let l = lock_path(&q);
    fs::create_dir_all(l.parent().unwrap()).unwrap();
    let flag = q.flag();
    for kind in ["a", "b", "c"] {
        let bytes = if kind == "b" {
            "garbage".into()
        } else {
            line(4242, "p1", "901", "*", t0())
        };
        fs::write(&l, &bytes).unwrap();
        let g = if kind == "c" { read_lock(&l) } else { hold(&l) };
        let expected = match kind {
            "a" => held_refusal(&l, 4242, t0()),
            "b" => format!(
                "{me} refused: another {me} run holds item 901 of project p1\nWhy: one {me} run --queue per item; it holds the item lock {}, whose holder is not written yet or is not a line {me} wrote\nNext: wait for that run to end, then run {me} run again\n",
                l.display(),
                me = me!()
            ),
            _ => format!(
                "{me} refused: the item lock of item 901 of project p1 is busy\nWhy: other processes read {} at each of {me}'s 20 tries\nNext: find the process that holds a read lock on {} (lsof lists the processes that have it open; a stopped {me} status is one), let it end, then run {me} run again\n",
                l.display(),
                l.display(),
                me = me!()
            ),
        };
        let mut a = Run::start(&q, &q.p1, &[&flag], &format!("p1-{kind}"));
        a.finish(Some(1), 30);
        assert!(a.stdout().is_empty());
        assert_eq!(read(&a.err), expected);
        assert_eq!(fs::read(&l).unwrap(), bytes.as_bytes());
        q.no_run(&q.p1);
        no_slots_under(&q.folder, |n| {
            n.starts_with("session-") && n.ends_with(".lock")
                || n.starts_with("runner-") && n.ends_with(".lock")
        });
        drop(g);
    }
    let mut d = Run::start(&q, &q.p1, &[&flag], "p1-d");
    d.finish(Some(0), 60);
    check_holder(&l, d.child.id(), "*");
    free(&l);
}
#[test] // AC 19 (e)
fn unreadable_item_still_records_whole_project_before_item_refusal() {
    let q = QueueCase::new("item-lock-unreadable", 1, 1);
    area(&q, "Area: Bad Name!");
    commit(&q);
    let flag = q.flag();
    let mut e = Run::start(&q, &q.p1, &[&flag], "p1-e");
    e.finish(Some(1), 30);
    assert!(e.stdout().is_empty());
    assert_eq!(
        read(&e.err).lines().next(),
        Some(concat!(
            me!(),
            " refused: item file docs/items/item-901-readme-word.md cannot be read"
        ))
    );
    let l = lock_path(&q);
    check_holder(&l, e.child.id(), "*");
    free(&l);
    assert!(!q.events().lines().any(|l| l == "start p1"));
    assert!(!q.p1.join(".git/orq").exists());
}
