//! Item 035, criteria 7–9: lock areas at worktree start.
#![allow(dead_code)] // run_item_lock.rs's helpers copied whole for process isolation.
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

fn swap(q: &QueueCase, from: &str, to: &str) {
    let item = q.p1.join("docs/items/item-901-readme-word.md");
    let text = fs::read_to_string(&item).unwrap();
    assert!(text.contains(from), "missing {from:?}");
    fs::write(item, text.replace(from, to)).unwrap();
}
fn area_line(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .find(|l| l.starts_with("Area:"))
        .unwrap()
        .into()
}
#[test] // AC 7
fn other_checkout_branch_uses_main_areas_for_refused_and_successful_fresh_worktrees() {
    let q = QueueCase::new("035-start-main", 1, 1);
    area(&q, "Area: b, cli");
    commit(&q);
    q.c.git_ok(&q.p1, &["switch", "-q", "-c", "other"]);
    swap(&q, "Area: b, cli", "Area: c");
    commit(&q);
    let w = q.c.root.join("p1.orq/item-901");
    let l = lock_path(&q);
    swap(&q, "Area: c", "Area: e");
    let mut e = Run::start(&q, &q.p1, &["--worktree", &q.flag()], "item-901-e");
    e.finish(Some(1), 30);
    assert!(e.stdout().is_empty(), "{}", e.diagnostic());
    assert_eq!(
        read(&e.err).lines().next(),
        Some(
            format!(
                "{me} refused: item file docs/items/item-901-readme-word.md has changes in {}",
                q.p1.display(),
                me = me!()
            )
            .as_str()
        )
    );
    check_holder(&l, e.child.id(), "b,cli");
    assert!(!w.exists());
    assert!(!q.c.root.join("events").exists());
    free(&l);
    swap(&q, "Area: e", "Area: c");

    q.hold("item-901");
    let mut a = Run::start(&q, &q.p1, &["--worktree", &q.flag()], "item-901");
    a.event("start item-901");
    check_holder(&l, a.child.id(), "b,cli");
    assert_eq!(
        area_line(&w.join("docs/items/item-901-readme-word.md")),
        "Area: b, cli"
    );
    q.release("item-901");
    a.finish_raw(Some(0), 60);
    assert_eq!(
        a.stdout().lines().next(),
        Some(
            format!(
                "{me}: worktree {} created for {BRANCH} from main",
                w.display(),
                me = me!()
            )
            .as_str()
        )
    );
    assert_eq!(
        a.stdout().lines().last(),
        Some(
            format!(
                "{me}: worktree {} removed; {BRANCH} stays",
                w.display(),
                me = me!()
            )
            .as_str()
        )
    );
    assert_eq!(q.c.git_ok(&q.p1, &["branch", "--show-current"]), "other");
}
#[test] // AC 8
fn existing_item_branch_without_worktree_uses_its_areas_instead_of_main() {
    let q = QueueCase::new("035-start-item", 1, 1);
    area(&q, "Area: d");
    commit(&q);
    q.c.git_ok(&q.p1, &["branch", BRANCH]);
    swap(&q, "Area: d", "Area: b, cli");
    commit(&q);
    let w = q.c.root.join("p1.orq/item-901");
    q.hold("item-901");
    let mut a = Run::start(&q, &q.p1, &["--worktree", &q.flag()], "item-901");
    a.event("start item-901");
    check_holder(&lock_path(&q), a.child.id(), "d");
    assert_eq!(
        area_line(&w.join("docs/items/item-901-readme-word.md")),
        "Area: d"
    );
    q.release("item-901");
    a.finish_raw(Some(0), 60);
    assert_eq!(
        a.stdout().lines().next(),
        Some(
            format!(
                "{me}: worktree {} created for {BRANCH}",
                w.display(),
                me = me!()
            )
            .as_str()
        )
    );
    assert_eq!(
        a.stdout().lines().last(),
        Some(
            format!(
                "{me}: worktree {} removed; {BRANCH} stays",
                w.display(),
                me = me!()
            )
            .as_str()
        )
    );
}
#[test] // AC 9
fn missing_item_at_start_records_whole_project_before_worktree_refusal() {
    let q = QueueCase::new("035-start-missing", 1, 1);
    q.c.git_ok(&q.p1, &["switch", "-q", "-c", "other"]);
    area(&q, "Area: c");
    commit(&q);
    q.c.git_ok(&q.p1, &["switch", "-q", "main"]);
    q.c.git_ok(&q.p1, &["rm", "-q", "docs/items/item-901-readme-word.md"]);
    q.c.git_ok(&q.p1, &["commit", "-q", "-m", "rm"]);
    q.c.git_ok(&q.p1, &["switch", "-q", "other"]);
    let mut a = Run::start(&q, &q.p1, &["--worktree", &q.flag()], "item-901");
    a.finish(Some(1), 30);
    assert!(a.stdout().is_empty(), "{}", a.diagnostic());
    assert_eq!(
        read(&a.err).lines().next(),
        Some(concat!(
            me!(),
            " refused: item file docs/items/item-901-readme-word.md is not committed on main"
        ))
    );
    check_holder(&lock_path(&q), a.child.id(), "*");
    assert!(!q.c.root.join("p1.orq/item-901").exists());
    assert!(!q.c.root.join("events").exists());
}
