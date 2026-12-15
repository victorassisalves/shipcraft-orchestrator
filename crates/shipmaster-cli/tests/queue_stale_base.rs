//! Item 031: binary queue gate with real local origins and fake agents.
include!("fixtures/me.rs");

#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::os::unix::fs::PermissionsExt;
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
        cmd.output().unwrap()
    }
    fn log(&self, i: &str) -> PathBuf {
        self.d.join(format!("logs/p1-{i}.log"))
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
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn start(i: &str, p: &str, n: u32, at: &str) -> Value {
    let mut r = json!({"v":1,"kind":"start","item":i,"phase":p,"attempt":n,"agent":if p=="red"{"codex"}else{"claude"},"model":null,"effort":null,"at":at,"pack":"none","red_commit":null,"lock":null});
    if p == "fix" {
        r["reason"] = json!("review");
        r["head"] = json!("68d2538787714139583150e290eeaac5d4742506");
    }
    r
}
fn end(i: &str, p: &str, n: u32, at: &str, result: &str) -> Value {
    json!({"v":1,"kind":"end","item":i,"phase":p,"attempt":n,"at":at,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":null,"lock":null})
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
    fn gone(&self) -> String {
        let gone = self.c.root.join("gone.git");
        self.c.git_ok(
            &self.p,
            &["remote", "set-url", "origin", gone.to_str().unwrap()],
        );
        format!(
            "git fetch failed: exit 128: fatal: '{}' does not appear to be a git repository",
            gone.display()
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
    fn assert_fresh(&self, lines: &[String]) {
        assert_eq!(lines.len(), 3, "{lines:?}");
        let n = pid(&lines[0]);
        assert_eq!(
            lines,
            [
                format!(
                    "{me} queue: started p1 901 (fresh), pid {n}, log {}",
                    self.log("901").display(),
                    me = me!()
                ),
                format!(
                    "{me} queue: p1 901 ended with exit 1, pid {n}, log {}",
                    self.log("901").display(),
                    me = me!()
                ),
                ONCE.into()
            ]
        );
    }
}
fn output_lines(out: &Output) -> Vec<String> {
    text(&out.stdout).lines().map(str::to_owned).collect()
}
#[test] // 14 ordinary
fn stale_base_holds_fresh_but_resumes_and_never_moves_local_branches() {
    let f = Fixture::new("031-queue-resume");
    f.project(&[("901", "a"), ("902", "b")]);
    let o = f.origin();
    f.ahead(&o);
    let wt = f.c.root.join("p1.orq/item-902");
    f.c.git_ok(
        &f.p,
        &[
            "worktree",
            "add",
            "-b",
            "item/902-w",
            wt.to_str().unwrap(),
            "main",
        ],
    );
    f.c.write_at(
        &f.p,
        ".git/orq/journal.jsonl",
        &format!(
            "{}\n{}\n",
            start("902", "green", 1, "2026-12-06T14:03:07.120Z"),
            end("902", "green", 1, "2026-12-06T14:03:07.120Z", "interrupted")
        ),
    );
    fs::create_dir_all(f.d.join("items")).unwrap();
    fs::write(f.d.join("items/p1-902.lock"), "{\"v\":1,\"pid\":4242,\"project\":\"p1\",\"id\":\"902\",\"areas\":\"b\",\"since\":\"2026-12-06T14:03:06.120Z\"}\n").unwrap();
    f.queue(&["901", "902"]);
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    let heads = f.c.git_ok(&f.p, &["for-each-ref", "refs/heads"]);
    let out = f.run(true);
    ok(&out);
    let ls = output_lines(&out);
    assert_eq!(ls.len(), 4, "{ls:?}");
    assert_eq!(ls[0], f.stale());
    let n = pid(&ls[1]);
    assert_eq!(
        ls[1],
        format!(
            "{me} queue: started p1 902 (resume), pid {n}, log {}",
            f.log("902").display(),
            me = me!()
        )
    );
    assert!(ls[2].starts_with(concat!(me!(), " queue: p1 902 ended with ")));
    assert!(ls[2].ends_with(&format!(", pid {n}, log {}", f.log("902").display())));
    assert_eq!(ls[3], ONCE);
    assert!(!f.c.root.join("hold/item-901.pid").exists());
    assert!(!f.log("901").exists());
    assert_eq!(f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]), m);
    assert_eq!(f.c.git_ok(&f.p, &["for-each-ref", "refs/heads"]), heads);
    assert_eq!(
        f.c.git_ok(&f.p, &["rev-parse", "refs/remotes/origin/main"]),
        f.c.git_ok(&o, &["rev-parse", "main"])
    );
    assert_eq!(f.c.git_ok(&f.p, &["tag", "-l"]), "");
    assert!(!f.p.join(".git/FETCH_HEAD").exists());
    assert_eq!(f.fetches(), [FETCH]);
    for call in f.calls() {
        assert!(
            !matches!(
                call.split_whitespace().next(),
                Some("pull" | "merge" | "push" | "rebase" | "reset" | "update-ref")
            ),
            "{call}"
        );
    }
    let status =
        f.c.clean_command(Path::new(BIN), f.q.parent().unwrap())
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .env("LC_ALL", "C")
            .env("PATH", f.c.child_path())
            .args(["status", f.q.to_str().unwrap()])
            .output()
            .unwrap();
    ok(&status);
    assert_eq!(text(&status.stdout).lines().find(|l| l.starts_with("now p1 901:")), Some(format!("now p1 901: waits: stale base, main is 1 commit behind the last fetched origin/main; run git -C {} pull --ff-only; areas a", f.p.display()).as_str()));
}
#[test] // 14 boundary
fn after_person_pulls_the_fresh_item_starts_on_next_run() {
    let f = Fixture::new("031-queue-pull");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.ahead(&o);
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    assert_eq!(output_lines(&out), [f.stale(), ONCE.into()]);
    f.no_children();
    assert!(!f.d.join("logs").exists());
    f.c.git_ok(&f.p, &["pull", "--ff-only"]);
    assert_eq!(
        f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]),
        f.c.git_ok(&o, &["rev-parse", "main"])
    );
    let out = f.run(true);
    ok(&out);
    f.assert_fresh(&output_lines(&out));
    assert_eq!(f.fetches(), [FETCH, FETCH]);
}
#[test] // 15 fallback
fn failed_fetch_starts_fresh_when_last_fetched_base_is_current() {
    let f = Fixture::new("031-queue-fallback");
    f.project(&[("901", "a")]);
    f.origin();
    let before = f.c.git_ok(&f.p, &["rev-parse", "refs/remotes/origin/main"]);
    let gone = f.gone();
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    let ls = output_lines(&out);
    assert_eq!(ls.len(), 4, "{ls:?}");
    assert_eq!(
        ls[0],
        format!(
            "{me} queue: cannot fetch origin main; the last fetched origin/main decides, and main is not behind it: p1: {gone}",
            me = me!()
        )
    );
    f.assert_fresh(&ls[1..]);
    assert_eq!(f.fetches(), [FETCH]);
    assert_eq!(
        f.c.git_ok(&f.p, &["rev-parse", "refs/remotes/origin/main"]),
        before
    );
}
#[test] // 15 stale gather
fn already_fetched_stale_base_holds_without_another_fetch() {
    let f = Fixture::new("031-queue-known-stale");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.ahead(&o);
    f.fetch_setup();
    f.gone();
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    assert_eq!(output_lines(&out), [f.stale(), ONCE.into()]);
    assert!(f.fetches().is_empty());
    f.no_children();
}
#[test] // 15 never fetched
fn failed_first_fetch_holds_fresh_until_a_fetch_works() {
    let f = Fixture::new("031-queue-never-fetched");
    f.project(&[("901", "a")]);
    let gone = f.c.root.join("gone.git");
    f.c.git_ok(&f.p, &["remote", "add", "origin", gone.to_str().unwrap()]);
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    let error = format!(
        "git fetch failed: exit 128: fatal: '{}' does not appear to be a git repository",
        gone.display()
    );
    assert_eq!(
        output_lines(&out),
        [
            format!(
                "{me} queue: project p1 waits for its base: origin/main was never fetched, and {error}; nothing fresh starts in p1 until a fetch works",
                me = me!()
            ),
            ONCE.into()
        ]
    );
    assert_eq!(f.fetches(), [FETCH]);
    f.no_children();
    assert!(!f.d.join("logs").exists());
}

#[test] // 17
fn symbolic_remote_main_holds_fresh_without_fetching_and_status_reports_read_error() {
    let f = Fixture::new("031-queue-symbolic-main");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.c.git_ok(&f.p, &["commit", "--allow-empty", "-m", "local"]);
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    f.c.git_ok(&f.p, &["switch", "-c", "work"]);
    f.c.git_ok(
        &f.p,
        &[
            "symbolic-ref",
            "refs/remotes/origin/main",
            "refs/heads/main",
        ],
    );
    f.ahead(&o);
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    assert_eq!(
        output_lines(&out),
        [
            concat!(
                me!(),
                " queue: project p1 waits for its base: git symbolic-ref failed: refs/remotes/origin/main is a symbolic ref to refs/heads/main; nothing fresh starts in p1 until it can be read"
            ),
            ONCE
        ]
    );
    assert!(f.fetches().is_empty());
    assert_eq!(f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]), m);
    f.no_children();
    assert!(!f.d.join("logs").exists());
    let status =
        f.c.clean_command(Path::new(BIN), f.q.parent().unwrap())
            .env_remove("ORQ_SESSION")
            .env_remove("SHIPMASTER_SESSION")
            .env("LC_ALL", "C")
            .env("PATH", f.c.child_path())
            .args(["status", f.q.to_str().unwrap()])
            .output()
            .unwrap();
    ok(&status);
    assert_eq!(
        text(&status.stdout)
            .lines()
            .find(|l| l.starts_with("now p1 901:")),
        Some(
            "now p1 901: waits: stale base, it cannot be read: git symbolic-ref failed: refs/remotes/origin/main is a symbolic ref to refs/heads/main; areas a"
        )
    );
}

#[test] // 19
fn symbolic_local_main_holds_fresh_without_fetching_or_moving_main() {
    let f = Fixture::new("031-queue-symbolic-local-main");
    f.project(&[("901", "a")]);
    let o = f.origin();
    f.c.git_ok(&f.p, &["switch", "-c", "work"]);
    f.c.git_ok(
        &f.p,
        &[
            "symbolic-ref",
            "refs/heads/main",
            "refs/remotes/origin/main",
        ],
    );
    let m = f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]);
    f.ahead(&o);
    f.queue(&["901"]);
    let out = f.run(true);
    ok(&out);
    assert_eq!(
        output_lines(&out),
        [
            concat!(
                me!(),
                " queue: project p1 waits for its base: git for-each-ref failed: refs/heads/main is a symbolic ref to refs/remotes/origin/main; nothing fresh starts in p1 until it can be read"
            ),
            ONCE
        ]
    );
    assert!(f.fetches().is_empty());
    assert_eq!(f.c.git_ok(&f.p, &["rev-parse", "refs/heads/main"]), m);
    f.no_children();
    assert!(!f.d.join("logs").exists());
}
