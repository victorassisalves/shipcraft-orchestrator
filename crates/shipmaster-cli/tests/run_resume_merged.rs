#![allow(dead_code)] // Guard copied unchanged from run_worktree.rs.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;
fn pid_at(path: &Path) -> Option<u32> {
    let s = fs::read_to_string(path).ok()?;
    s.strip_suffix('\n')?.parse().ok().filter(|p| *p > 1)
}
fn kill(c: &Case, args: &[&str]) -> bool {
    c.clean_command(Path::new("/bin/kill"), &c.project)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}
struct Guard<'a> {
    c: &'a Case,
    child: Child,
    reaped: bool,
    agents: Vec<u32>,
    retired: Vec<u32>,
    name: &'static str,
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case, mut cmd: Command, name: &'static str) -> Self {
        let child = cmd
            .stdout(fs::File::create(c.root.join(format!("{name}.stdout"))).unwrap())
            .stderr(fs::File::create(c.root.join(format!("{name}.stderr"))).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            c,
            child,
            reaped: false,
            agents: vec![],
            retired: vec![],
            name,
        }
    }
    fn running(&mut self, label: &str) {
        if let Some(status) = self.child.try_wait().expect(concat!("try_wait ", me!())) {
            self.reaped = true;
            panic!("{label}: {me} exited early: {status}", me = me!());
        }
    }
    fn ready(&mut self, name: &str) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            self.running(name);
            if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready"))) {
                if matches!(name, "claude" | "codex") {
                    self.agents.push(pid);
                }
                return pid;
            }
            assert!(Instant::now() < deadline, "claude ready deadline");
            thread::sleep(Duration::from_millis(50));
        }
    }
    fn signal(&mut self, signal: &str) {
        self.running(signal);
        assert!(
            kill(self.c, &["-s", signal, &self.child.id().to_string()]),
            "send {signal}"
        );
    }
    fn finish(&mut self) -> Output {
        let deadline = Instant::now() + Duration::from_secs(15);
        let status = loop {
            if let Some(status) = self.child.try_wait().expect(concat!("try_wait ", me!())) {
                self.reaped = true;
                break status;
            }
            assert!(Instant::now() < deadline, "{me} exit deadline", me = me!());
            thread::sleep(Duration::from_millis(50));
        };
        Output {
            status,
            stdout: fs::read(self.c.root.join(format!("{}.stdout", self.name))).unwrap(),
            stderr: fs::read(self.c.root.join(format!("{}.stderr", self.name))).unwrap(),
        }
    }
    fn gone(&mut self, pid: u32) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if !kill(self.c, &["-0", &pid.to_string()]) {
                self.agents.retain(|p| *p != pid);
                self.retired.push(pid);
                return;
            }
            assert!(Instant::now() < deadline, "agent pid {pid} remains");
            thread::sleep(Duration::from_millis(50));
        }
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if !self.reaped {
            kill(
                self.c,
                &["-s", "KILL", "--", &format!("-{}", self.child.id())],
            );
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        if matches!(self.name, "first" | "run") {
            for name in ["claude", "codex"] {
                if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready")))
                    && !self.retired.contains(&pid)
                    && !self.agents.contains(&pid)
                {
                    self.agents.push(pid);
                }
            }
        }
        // A gh/shipcraft waiting fake belongs to this orq's group, even after orq
        // exited on a signal. Only groups created by this guard are targeted.
        if matches!(self.name, "first" | "run")
            && (self.c.root.join("gh.ready").exists()
                || self.c.root.join("shipcraft.ready").exists())
        {
            kill(
                self.c,
                &["-s", "KILL", "--", &format!("-{}", self.child.id())],
            );
        }
        for pid in &self.agents {
            kill(self.c, &["-s", "KILL", "--", &format!("-{pid}")]);
        }
    }
}

const B: &str = "item/002-rounds-and-sha";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const TITLE: &str = "CI and review rounds, tied to the commit SHA (0.1 Pilot)";
fn w(c: &Case) -> PathBuf {
    c.root.join("project with spaces.orq/item-002")
}
fn commit(c: &Case, message: &str) {
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", message]);
}
fn script(c: &Case, name: &str, body: &str) {
    let path = c.root.join("bin").join(name);
    fs::write(
        &path,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> {}\n[ \"$(pwd -P)\" = {} ] || exit 97\n{body}\n",
            quote(&c.root.join(format!("{name}.calls"))),
            quote(&w(c))
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}
fn setup(c: &Case, view: &str) {
    c.init();
    for (dest, source) in [
        (".shipcraft.toml", "shipcraft.toml"),
        (
            "docs/items/item-002-rounds-and-sha.md",
            "item-002-rounds-and-sha.md",
        ),
        (".shipcraft/briefs/red.md", "brief-red.md"),
        (".shipcraft/briefs/green.md", "brief-green.md"),
    ] {
        c.write(dest, &fs::read_to_string(fixture(source)).unwrap());
    }
    c.write(".gitignore", "ignored/\n");
    commit(c, "baseline");
    c.git(&["switch", "-c", B]);
    c.write("crates/demo/tests/red case.rs", "RED test\n");
    c.write(L, include_str!("fixtures/lock-open.json"));
    commit(c, "test: RED for item 002");
    c.write("crates/demo/src/green.rs", "GREEN code\n");
    commit(c, "feat: GREEN");
    c.write(L, include_str!("fixtures/lock-closed.json"));
    commit(c, "chore(shipcraft): close lock 66a3beb6a1da");
    c.write("crates/demo/src/green.rs", "GREEN code, formatted\n");
    commit(c, "style: after the lock closed");
    c.git(&["switch", "main"]);
    c.git(&["worktree", "add", w(c).to_str().unwrap(), B]);
    script(
        c,
        "shipcraft",
        &format!(
            "[ \"$#\" = 1 ] && [ \"$1\" = status ] || exit 97\n/bin/cat {}",
            quote(&fixture("status.txt"))
        ),
    );
    script(
        c,
        "gh",
        &format!(
            r#"[ "$#" = 5 ] && [ "$1" = pr ] && [ "$2" = view ] && [ "$3" = '{B}' ] && [ "$4" = --json ] && [ "$5" = number,state,headRefOid,mergeCommit,url ] || exit 97
printf 'view\n' >> {}
head=$(git rev-parse HEAD) || exit 97
/usr/bin/sed "s/{H}/$head/g" {}
"#,
            quote(&c.root.join("gh.views")),
            quote(&fixture(view))
        ),
    );
    for name in ["codex", "claude"] {
        script(c, name, "exit 97");
    }
    fs::create_dir(c.root.join("tmp")).unwrap();
}
fn invoke(c: &Case) -> Output {
    let mut cmd = c.clean_command(
        Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
        &c.project,
    );
    cmd.env(
        "PATH",
        format!(
            "{}:{}",
            c.root.join("bin").display(),
            c.root.join("tools").display()
        ),
    )
    .env("TMPDIR", c.root.join("tmp"))
    .args(["run", c.project.to_str().unwrap(), "002", "--worktree"]);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GH_") || key.to_string_lossy().starts_with("GITHUB_")
        {
            cmd.env_remove(key);
        }
    }
    Guard::start(c, cmd, "run").finish()
}
fn no_agent(c: &Case) {
    for name in ["codex.calls", "claude.calls"] {
        assert!(!c.root.join(name).exists(), "{name}");
    }
}
#[test] // criterion 5
fn merged_outside_orq_after_close_finishes_and_removes_worktree() {
    let c = Case::new("034-merged");
    setup(&c, "pr-view-13-merged.json");
    let g = c.git(&["rev-parse", B]);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(text(&out.stderr), "");
    let worktree = w(&c);
    let worktree = worktree.display();
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me}: worktree {worktree} reused for {B}\n{me}: item 002: {TITLE}\n{me}: resuming item 002 at pr on {B}\n{me}: merged {M}\n{me}: done: item 002\n{me}: worktree {worktree} removed; {B} stays\n",
            me = me!()
        )
    );
    assert!(!w(&c).exists());
    assert_eq!(
        c.git(&["worktree", "list", "--porcelain"])
            .lines()
            .filter(|s| s.starts_with("worktree "))
            .count(),
        1
    );
    assert_eq!(c.git(&["rev-parse", B]), g);
    assert_eq!(
        fs::read_to_string(c.root.join("gh.views")).unwrap(),
        "view\n"
    );
    assert!(
        !fs::read_to_string(c.root.join("shipcraft.calls"))
            .unwrap()
            .lines()
            .any(|s| s == "pr")
    );
    no_agent(&c);
    let bytes = fs::read(c.project.join(".git/orq/journal.jsonl")).unwrap();
    assert!(bytes.ends_with(b"\n"));
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 1);
    let row: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert!(shipmaster_core::Timestamp::parse(row["at"].as_str().unwrap()).is_some());
    assert_eq!(
        row,
        serde_json::json!({"v":1,"kind":"merged","item":"002","at":row["at"],"pr":13,"head":g,"merge_commit":M,"branch":B,"lock":".shipcraft/locks/66a3beb6a1da.json"})
    );
}
#[test] // criterion 6
fn open_pr_after_close_keeps_refusal_and_worktree_but_reads_pr_once() {
    let c = Case::new("034-open");
    setup(&c, "pr-view-13-open-made.json");
    let g = c.git(&["rev-parse", B]);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: {B} has commits after lock {L} closed\nWhy: Shipcraft's hook judges no commit made after a lock closes, and {me} opens a PR only at the commit that closed the lock\nNext: check git log main..{B}; move the later commits to a new RED and GREEN as AGENTS.md says, or drop them, then run {me} run again\n",
            me = me!()
        )
    );
    let worktree = w(&c);
    let worktree = worktree.display();
    let project = c.project.display();
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me}: worktree {worktree} reused for {B}\n{me}: worktree {worktree} kept for {B}; run the Next line's commands in {worktree} (git switch main fails there), then go on with {me} run {project} 002 --worktree; to start over, once no {me} run or session uses it: git worktree remove {worktree} && git branch -D {B} (this drops every commit on {B})\n",
            me = me!()
        )
    );
    assert!(w(&c).exists());
    assert_eq!(c.git_ok(&w(&c), &["branch", "--show-current"]), B);
    assert_eq!(c.git_ok(&w(&c), &["rev-parse", "HEAD"]), g);
    no_agent(&c);
    assert_eq!(
        fs::read_to_string(c.root.join("gh.views")).unwrap_or_default(),
        "view\n",
        "the after-close path must read the PR once"
    );
}
