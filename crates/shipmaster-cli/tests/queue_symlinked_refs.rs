//! Item 061: a symlinked base holds fresh items without fetching.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
use serde_json::json;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Output,
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ONCE: &str = concat!(
    me!(),
    " queue: done (--once): every child this ",
    me!(),
    " queue started has ended"
);
const FETCH: &str = "fetch --refmap= --no-tags --no-prune --no-write-fetch-head --no-recurse-submodules --no-auto-maintenance --quiet origin +refs/heads/main:refs/remotes/origin/main";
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
        s.fake("shipcraft",r#"n=$(basename "$PWD")
echo $$ > "$d/hold/$n.pid.tmp"
mv "$d/hold/$n.pid.tmp" "$d/hold/$n.pid"
trap 'echo "INT $n" >> "$d/signals"' INT
trap 'echo "TERM $n" >> "$d/signals"' TERM
trap 'echo "HUP $n" >> "$d/signals"' HUP
count=0
while [ -e "$d/hold/$n.hold" ]; do count=$((count+1)); [ "$count" -le 600 ] || exit 98; sleep 0.05; done
exit 97"#);
        for name in ["gh", "codex", "claude"] {
            s.fake(name, "echo \"$0 $*\" >> \"$d/calls\"\nexit 97");
        }
        let shim = s.c.root.join("bin/git");
        fs::write(
            &shim,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> {}\nexec {} \"$@\"\n",
                quote(&s.c.root.join("git-calls")),
                quote(&s.c.git_program)
            ),
        )
        .unwrap();
        fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();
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
    fn command(&self, args: &[&str]) -> std::process::Command {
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
        .env("LC_ALL", "C")
        .arg("queue")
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
        write_set::prepare(&mut cmd, &self.c.root);
        let snap = write_set::before(&cmd, &self.c.root, &["git-calls", "calls", "hold/**"]);
        let out = cmd.output().unwrap();
        snap.after();
        out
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
        if !std::thread::panicking() {
            assert!(
                !self.c.root.join("calls").exists(),
                "a live-facing fake was called"
            );
        }
    }
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
impl Fixture {
    fn origin(&self) -> PathBuf {
        let o = self.c.root.join("origin.git");
        fs::create_dir(&o).unwrap();
        self.c.git_ok(&o, &["init", "--bare", "-b", "main"]);
        self.c.no_auto_maintenance_at(&o);
        self.c
            .git_ok(&self.p, &["push", o.to_str().unwrap(), "main"]);
        self.c
            .git_ok(&self.p, &["remote", "add", "origin", o.to_str().unwrap()]);
        self.fetch_setup();
        self.c.git_ok(
            &self.p,
            &["branch", "--set-upstream-to=origin/main", "main"],
        );
        o
    }
    fn fetch_setup(&self) {
        self.c.git_ok(
            &self.p,
            &[
                "fetch",
                "--no-write-fetch-head",
                "--no-auto-maintenance",
                "origin",
                "+refs/heads/main:refs/remotes/origin/main",
            ],
        );
    }
    fn ahead(&self, o: &Path) {
        let up = self.c.root.join("up");
        fs::create_dir(&up).unwrap();
        self.c.git_ok(&up, &["clone", o.to_str().unwrap(), "."]);
        self.c.no_auto_maintenance_at(&up);
        // init_at's configuration, without reinitializing the clone.
        for (key, value) in [
            ("user.name", "t"),
            ("user.email", "t@example.invalid"),
            ("commit.gpgsign", "false"),
            (
                "core.hooksPath",
                self.c.root.join("hooks").to_str().unwrap(),
            ),
        ] {
            self.c.git_ok(&up, &["config", key, value]);
        }
        self.c.git_ok(&up, &["commit", "--allow-empty", "-m", "up"]);
        self.c.git_ok(&up, &["push", "origin", "main"]);
    }
    fn stale(&self) -> String {
        format!(
            "{me} queue: project p1 waits for its base: main is 1 commit behind the last fetched origin/main; nothing fresh starts in p1 until git -C {} pull --ff-only",
            self.p.display(),
            me = me!()
        )
    }
    fn fetches(&self) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|s| s.split_whitespace().next() == Some("fetch"))
            .collect()
    }
    fn calls(&self) -> Vec<String> {
        fs::read_to_string(self.c.root.join("git-calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}
fn output_lines(out: &Output) -> Vec<String> {
    text(&out.stdout).lines().map(str::to_owned).collect()
}
fn unread(detail: &str) -> String {
    format!(
        "{me} queue: project p1 waits for its base: git refs failed: {detail}; nothing fresh starts in p1 until it can be read",
        me = me!()
    )
}
impl Fixture {
    fn held(&self, detail: &str, m: &str) {
        let out = self.run(true);
        ok(&out);
        assert_eq!(output_lines(&out), [unread(detail), ONCE.into()]);
        assert!(self.fetches().is_empty());
        assert_eq!(self.c.git_ok(&self.p, &["rev-parse", "refs/heads/main"]), m);
        self.no_children();
        assert!(!self.d.join("logs").exists());
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .env("LC_ALL", "C")
            .env("PATH", self.c.child_path())
            .args(["status", self.q.to_str().unwrap()]);
        write_set::prepare(&mut cmd, &self.c.root);
        let snap = write_set::before(&cmd, &self.c.root, &["git-calls", "calls"]);
        let status = cmd.output().unwrap();
        snap.after();
        ok(&status);
        let expected = format!(
            "now p1 901: waits: stale base, it cannot be read: git refs failed: {detail}; areas a"
        );
        assert_eq!(
            text(&status.stdout)
                .lines()
                .find(|l| l.starts_with("now p1 901:")),
            Some(expected.as_str())
        );
    }
}
#[test]
fn symlinked_remote_origin_holds_fresh_without_fetching_or_moving_main() {
    let f = Fixture::new("061-10");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.c.git_ok(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    fs::remove_dir_all(f.p.join(".git/refs/remotes/origin")).unwrap();
    symlink("../heads", f.p.join(".git/refs/remotes/origin")).unwrap();
    f.ahead(&o);
    f.queue(&["901"]);
    f.held("refs/remotes/origin is a symlink", &m);
}
#[test]
fn symlinked_local_main_file_holds_fresh_without_fetching_or_moving_main() {
    let f = Fixture::new("061-11");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.c.git_ok(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    f.c.git_ok(
        &f.p,
        &["update-ref", "refs/remotes/origin/main", "refs/heads/main"],
    );
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    fs::remove_file(f.p.join(".git/refs/heads/main")).unwrap();
    symlink("../remotes/origin/main", f.p.join(".git/refs/heads/main")).unwrap();
    f.ahead(&o);
    f.queue(&["901"]);
    f.held("refs/heads/main is a symlink", &m);
}
#[test]
fn a_symlink_outside_the_walk_still_fetches_and_holds_a_stale_base() {
    let f = Fixture::new("061-12");
    f.project(&[("901", "a")]);
    let o = f.origin();
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    fs::create_dir(f.p.join(".git/parked")).unwrap();
    symlink("../../parked", f.p.join(".git/refs/remotes/upstream")).unwrap();
    f.ahead(&o);
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    assert_eq!(output_lines(&out), [f.stale(), ONCE.into()]);
    assert_eq!(f.fetches(), [FETCH]);
    assert_eq!(f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]), m);
    f.no_children();
}
