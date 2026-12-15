//! Item 060: the two escape runs with real git and no installed agent tools.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use std::fs;
use std::os::unix::{fs::symlink, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;
const B: &str = "item/901-readme-word";
const MISSING: &str = concat!(
    me!(),
    " refused: shipcraft is not installed or not on PATH\nWhy: ",
    me!(),
    " reads the project's state through Shipcraft and could not start it\nNext: install Shipcraft or put it on PATH, then run again\n"
);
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
    name: &'static str,
    snap: Option<write_set::Snap>,
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case, mut cmd: Command, name: &'static str) -> Self {
        write_set::prepare(&mut cmd, &c.root);
        let snap = write_set::before(
            &cmd,
            &c.root,
            &[&format!("{name}.stdout"), &format!("{name}.stderr")],
        );
        let child = cmd
            .stdout(fs::File::create(c.root.join(format!("{name}.stdout"))).unwrap())
            .stderr(fs::File::create(c.root.join(format!("{name}.stderr"))).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            snap: Some(snap),
            c,
            child,
            reaped: false,
            name,
        }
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
        self.snap.take().unwrap().after();
        Output {
            status,
            stdout: fs::read(self.c.root.join(format!("{}.stdout", self.name))).unwrap(),
            stderr: fs::read(self.c.root.join(format!("{}.stderr", self.name))).unwrap(),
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
    }
}
fn run_child(c: &Case, cmd: Command, name: &'static str) -> Output {
    Guard::start(c, cmd, name).finish()
}
fn setup(name: &str) -> Case {
    let c = Case::new(name);
    c.init();
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    c.write(
        "docs/items/item-901-readme-word.md",
        include_str!("fixtures/item-901-readme-word.md"),
    );
    c.write("README.md", "teh word\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    fs::create_dir(c.root.join("tmp")).unwrap();
    fs::create_dir(c.root.join("elsewhere")).unwrap();
    symlink(
        c.root.join("elsewhere"),
        c.root.join("project with spaces.orq"),
    )
    .unwrap();
    c
}
fn w(c: &Case) -> PathBuf {
    c.root.join("project with spaces.orq/item-901")
}
fn invoke(c: &Case) -> Output {
    let mut cmd = c.clean_command(
        Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
        &c.project,
    );
    cmd.env("PATH", c.root.join("tools"))
        .env("TMPDIR", c.root.join("tmp"))
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION")
        .args(["run", c.project.to_str().unwrap(), "901", "--worktree"]);
    run_child(c, cmd, "run")
}
fn records(c: &Case) -> Vec<PathBuf> {
    c.git(&["worktree", "list", "--porcelain"])
        .lines()
        .filter_map(|line| line.strip_prefix("worktree ").map(PathBuf::from))
        .collect()
}
#[test]
fn symlinked_orq_folder_run_removes_its_worktree_and_branch() {
    let c = setup("symlink-remove");
    let out = invoke(&c);
    let w = w(&c);
    let w = w.display();
    let p = c.project.display();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stderr), MISSING);
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me}: worktree {w} created for {B} from main\n{me}: worktree {w} removed and {B} deleted: the run left no commit there; follow the refusal's Next on main, not on {B}, then run {me} run {p} 901 --worktree\n",
            me = me!()
        )
    );
    assert_eq!(records(&c), vec![c.project.clone()]);
    assert!(c.git(&["branch", "--list", B]).is_empty());
    assert_eq!(
        fs::read_link(c.root.join("project with spaces.orq")).unwrap(),
        c.root.join("elsewhere")
    );
    let target = c.root.join("elsewhere");
    assert!(target.is_dir());
    assert!(!target.is_symlink());
    assert!(fs::read_dir(target).unwrap().next().is_none());
}
#[test]
fn symlinked_orq_folder_kept_worktree_is_reused() {
    let c = setup("symlink-reuse");
    let worktree = w(&c);
    c.git(&[
        "worktree",
        "add",
        "-b",
        B,
        worktree.to_str().unwrap(),
        "refs/heads/main",
    ]);
    let out = invoke(&c);
    let w = worktree.display();
    let p = c.project.display();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stderr), MISSING);
    assert_eq!(
        text(&out.stdout),
        format!(
            "{me}: worktree {w} reused for {B}\n{me}: worktree {w} kept for {B}; run the Next line's commands in {w} (git switch main fails there), then go on with {me} run {p} 901 --worktree; to start over, once no {me} run or session uses it: git worktree remove {w} && git branch -D {B} (this drops every commit on {B})\n",
            me = me!()
        )
    );
    assert_eq!(
        records(&c),
        vec![c.project.clone(), c.root.join("elsewhere/item-901")]
    );
    c.git(&["show-ref", "--verify", &format!("refs/heads/{B}")]);
}
