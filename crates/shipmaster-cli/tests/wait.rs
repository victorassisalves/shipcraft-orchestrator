//! Item 144: wait through the real CLI; no live hosting or agent tools.
#![cfg(unix)]
include!("fixtures/me.rs");
#[path = "fixtures/run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::os::unix::{ffi::OsStringExt, fs::PermissionsExt, process::CommandExt};
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const USAGE: &str = "shipmaster: usage: shipmaster wait [<file>] <project> <id> [--after-merge] [--timeout=<minutes>]\n";
#[allow(dead_code)]
mod mechanical {
    use super::{run_child, support::*};
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::process::{Command, Output};
    pub(super) const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
    pub(super) const ITEM: &str = "docs/items/item-901-readme-word.md";
    pub(super) const BRANCH: &str = "item/901-readme-word";
    pub(super) const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
    pub(super) fn record(c: &Case, name: &str) -> String {
        format!(
            "printf '%s\\n' \"$@\" >> {}\n",
            quote(&c.root.join(format!("{name}.calls")))
        )
    }
    pub(super) fn agent_record(c: &Case, name: &str) -> String {
        format!(
            "{}printf 'run\\n' >> {}\n",
            record(c, name),
            quote(&c.root.join(format!("{name}.runs")))
        )
    }
    pub(super) fn git_guard(_c: &Case, checkout: &Path) -> String {
        format!(
            "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
            quote(checkout)
        )
    }
    pub(super) fn codex_result() -> String {
        format!(
            r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
exit 0
"#,
            quote(&fixture("codex-red-last-message.txt")),
            quote(&fixture("codex-red-events.jsonl"))
        )
    }
    pub(super) const TITLE: &str = "Fix a word in the README (0.1 Pilot)";
    pub(super) const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
    pub(super) const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
    pub(super) const H: &str = "68d2538787714139583150e290eeaac5d4742506";
    pub(super) const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
    pub(super) fn pr_script(c: &Case, checkout: &Path) -> String {
        let end = format!(
            "/bin/cat {}\nexit 0",
            quote(&fixture("shipcraft-pr-approve.txt"))
        );
        format!(
            r#"[ "$#" = 5 ] && [ "$2" = --title ] && [ "$4" = --body ] || exit 97
case "$5" in /*) ;; *) exit 97;; esac
case "$5" in {}/*) exit 97;; esac
[ -f "$5" ] || exit 97
/bin/cp "$5" {}
{end}"#,
            quote(checkout),
            quote(&c.root.join("pr-body.txt"))
        )
    }
    pub(super) fn gh_fake(c: &Case, checkout: &Path) {
        let second = "pr-view-13-merged.json";
        let status = "status-68d2538-success.json";
        let ready = String::new();
        script(
            c,
            checkout,
            "gh",
            &format!(
                r#"{}{}head=$(git rev-parse HEAD) || exit 97
case "$1:$2" in
pr:view)
 [ "$#" = 5 ] && [ "$4" = --json ] && [ "$5" = number,state,headRefOid,mergeCommit,url ] || exit 97
 printf 'view\n' >> {}
 n=$(( $(/usr/bin/wc -l < {}) ))
 case "$n" in
  1) [ "$3" = '{}' ] || exit 97; /usr/bin/sed "s/{H}/$head/g" {} ;;
  2) [ "$3" = 13 ] || exit 97; /usr/bin/sed "s/{H}/$head/g" {}; {ready} ;;
  *) exit 97 ;;
 esac ;;
api:*)
 [ "$#" = 2 ] && [ "$2" = "repos/{{owner}}/{{repo}}/commits/$head/status?per_page=100" ] || exit 97
 /usr/bin/sed "s/{H}/$head/g;s/{D}/$head/g" {} ;;
*) exit 97 ;;
esac
"#,
                git_guard(c, checkout),
                record(c, "gh"),
                quote(&c.root.join("gh.views")),
                quote(&c.root.join("gh.views")),
                BRANCH,
                quote(&fixture("pr-view-13-open-made.json")),
                quote(&fixture(second)),
                quote(&fixture(status))
            ),
        );
    }
    fn script(c: &Case, checkout: &Path, name: &str, body: &str) {
        let path = c.root.join("bin").join(name);
        fs::write(
            &path,
            format!(
                "#!/bin/sh\n[ \"$(pwd -P)\" = {} ] || exit 97\n{}{}\n",
                quote(checkout),
                git_guard(c, checkout),
                body
            ),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    pub(super) fn command(c: &Case) -> Command {
        let mut cmd = c.clean_command(Path::new(BIN), &c.project);
        cmd.env(
            "PATH",
            format!(
                "{}:{}",
                c.root.join("bin").display(),
                c.root.join("tools").display()
            ),
        )
        .env("TMPDIR", c.root.join("tmp"))
        .args(["run", c.project.to_str().unwrap(), "901"]);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("GH_")
                || name.to_string_lossy().starts_with("GITHUB_")
            {
                cmd.env_remove(name);
            }
        }
        cmd
    }
    pub(super) fn invoke(c: &Case) -> Output {
        run_child(c, command(c), "run")
    }
    pub(super) fn lines(p: &[String]) -> String {
        format!("{}\n", p.join("\n"))
    }
    pub(super) fn read(c: &Case, name: &str) -> String {
        fs::read_to_string(c.root.join(name)).unwrap()
    }
    pub(super) fn tmp_empty(c: &Case) {
        assert!(fs::read_dir(c.root.join("tmp")).unwrap().next().is_none());
    }
    pub(super) fn prepare(c: &Case, mode: &str, checkout: &Path) {
        c.init();
        let config = include_str!("fixtures/shipcraft.toml");
        let config = if mode == "files" {
            config.replace(
                "green = \"claude\"",
                "green = { agent = \"codex\", model = \"gpt-6.1-sol\", effort = \"medium\" }",
            )
        } else {
            config.into()
        };
        c.write(".shipcraft.toml", &config);
        c.write(ITEM, include_str!("fixtures/item-901-readme-word.md"));
        c.write("README.md", "teh word\n");
        c.write(
            ".shipcraft/briefs/red.md",
            include_str!("fixtures/brief-red.md"),
        );
        c.write(
            ".shipcraft/briefs/green.md",
            include_str!("fixtures/brief-green.md"),
        );
        c.write(".gitignore", "ignored/\n");
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        script(
            c,
            checkout,
            "shipcraft",
            &format!(
                r#"{}case "$1" in
status)
  if [ -f '{}' ] && /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  /bin/mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
pr)
{}
;;
*) exit 97 ;;
esac
"#,
                record(c, "shipcraft"),
                LOCK,
                LOCK,
                quote(&fixture("lock-open.json")),
                quote(&fixture("status-open-lock.txt")),
                quote(&fixture("status.txt")),
                quote(&fixture("lock-open.json")),
                LOCK,
                quote(&fixture("red-stdout.txt")),
                quote(&fixture("red-stderr.txt")),
                pr_script(c, checkout)
            ),
        );
        for name in ["claude", "codex"] {
            let active =
                (mode == "files" && name == "codex") || (mode != "files" && name == "claude");
            let body = if !active {
                "exit 97\n".into()
            } else {
                let change = match mode {
                "committed" => "printf 'the word\\n' > README.md\ngit add --all || exit 97\ngit commit -q -m 'docs: fix a word in the README' || exit 97\n".into(),
                "files" => "printf 'the word\\n' > README.md\n".into(),
                "lock" => format!("/bin/mkdir -p tests\nprintf 'test\\n' > 'tests/new case.rs'\n{} red >/dev/null 2>&1 || exit 97\ngit add --all || exit 97\ngit commit -q -m 'test: RED by the fake claude' || exit 97\n",quote(&c.root.join("bin/shipcraft"))),
                "interrupt" => format!("printf 'the word\\n' > README.md\nprintf '%s\\n' \"$$\" > {}\nexec /bin/sleep 300\n",quote(&c.root.join("claude.ready"))),
                _ => panic!("unknown mode {mode}"),
            };
                let result = if name == "codex" {
                    codex_result()
                } else {
                    format!(
                        "/bin/cat {}\nexit 0\n",
                        quote(&fixture("claude-green-result.json"))
                    )
                };
                format!(
                    "case \"$*\" in\n*'You are the MECHANICAL session.'*)\n{change}{result};;\n*) exit 97;;\nesac\n"
                )
            };
            script(
                c,
                checkout,
                name,
                &format!(
                    "{}{}{}",
                    git_guard(c, checkout),
                    agent_record(c, name),
                    body
                ),
            );
        }
        fs::create_dir(c.root.join("tmp")).unwrap();
        gh_fake(c, checkout);
    }
    pub(super) fn prefix() -> Vec<String> {
        vec![
            format!("{me}: item 901: {TITLE}", me = me!()),
            format!("{me}: branch {BRANCH} created from main", me = me!()),
            concat!(
                me!(),
                ": mechanical lane: no RED and no lock; the green session makes the change"
            )
            .into(),
            concat!(me!(), ": green started: claude").into(),
            concat!(me!(), ": green ended: exit 0").into(),
        ]
    }
    pub(super) fn expected(_c: &Case, g: &str) -> Vec<String> {
        let mut p = prefix();
        p.extend([
        concat!(me!(), ": green committed: mechanical change, no lock").into(),
        format!("{me}: shipcraft pr started: chore: item 901, {TITLE}", me = me!()),
        concat!(me!(), ": shipcraft pr ended: exit 0").into(),
        format!("{me}: pr #13 {U} at {g}", me = me!()),
        format!("{me}: ci passed at {g}: on this machine: CI passed", me = me!()),
        format!("{me}: review approved at {g}: on this machine: APPROVE, Blocking 0 (codex)", me = me!()),
        format!("{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges", me = me!()),
        format!("{me}: merged {M}", me = me!()),concat!(me!(), ": done: item 901").into(),
    ]);
        p
    }
}

// Bounded children write files so a descendant retaining a pipe cannot hang a test.
struct Process {
    child: Child,
    stdout: PathBuf,
    stderr: PathBuf,
}
impl Process {
    fn spawn(c: &Case, mut cmd: Command, name: &str) -> Self {
        let stdout = c.root.join(format!("{name}.stdout"));
        let stderr = c.root.join(format!("{name}.stderr"));
        let child = cmd
            .stdout(File::create(&stdout).unwrap())
            .stderr(File::create(&stderr).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            child,
            stdout,
            stderr,
        }
    }
    fn finish(&mut self) -> Output {
        let until = Instant::now() + Duration::from_secs(55);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return Output {
                    status,
                    stdout: fs::read(&self.stdout).unwrap(),
                    stderr: fs::read(&self.stderr).unwrap(),
                };
            }
            assert!(
                Instant::now() < until,
                "child timed out: {}\n{}",
                fs::read_to_string(&self.stdout).unwrap(),
                fs::read_to_string(&self.stderr).unwrap()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn contains(&self, needle: &str) -> bool {
        let errors = fs::read_to_string(&self.stderr).unwrap();
        assert!(
            errors.is_empty(),
            "run failed before {needle}: {errors}\n{}",
            fs::read_to_string(&self.stdout).unwrap()
        );
        fs::read_to_string(&self.stdout).unwrap().contains(needle)
    }
}
fn signal(pid: u32, sig: &str, group: bool) {
    let target = if group {
        format!("-{pid}")
    } else {
        pid.to_string()
    };
    let _ = Command::new("/bin/kill")
        .args([&format!("-{sig}"), "--", &target])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
impl Drop for Process {
    fn drop(&mut self) {
        signal(self.child.id(), "KILL", true);
        let _ = self.child.wait();
    }
}
fn run_child(c: &Case, cmd: Command, name: &str) -> Output {
    Process::spawn(c, cmd, name).finish()
}
fn until(what: &str, mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !condition() {
        assert!(Instant::now() < deadline, "did not reach {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}
struct Fixture {
    c: Case,
    q: PathBuf,
    d: PathBuf,
    tree: PathBuf,
    started: std::cell::Cell<bool>,
}
impl Fixture {
    fn new(name: &str, listed: bool) -> Self {
        let c = Case::new(&format!("144-{name}"));
        fs::create_dir(c.root.join("queues")).unwrap();
        let q = c.root.join("queues/q.toml");
        let d = c.root.join("queues/q.toml.orq");
        let tree = c.root.join("project with spaces.orq/item-901");
        mechanical::prepare(&c, "files", &tree);
        let f = Self {
            c,
            q,
            d,
            tree,
            started: std::cell::Cell::new(false),
        };
        f.queue(listed, "now");
        f.fake(
            "gh",
            &format!(
                r#"head=$(git rev-parse HEAD) || exit 97
printf '%s\n' "$*" >> {calls}
case "$1:$2" in
pr:view)
 if [ -f {merged} ]; then input={merged_json}; else input={open_json}; fi
 /usr/bin/sed "s/{old}/$head/g" "$input" ;;
api:*) /usr/bin/sed "s/{old}/$head/g;s/{status_old}/$head/g" {status} ;;
*) exit 97 ;;
esac"#,
                calls = quote(&f.c.root.join("gh.calls")),
                merged = quote(&f.c.root.join("merged")),
                merged_json = quote(&support::fixture("pr-view-13-merged.json")),
                open_json = quote(&support::fixture("pr-view-13-open-made.json")),
                old = mechanical::H,
                status_old = mechanical::D,
                status = quote(&support::fixture("status-68d2538-success.json"))
            ),
        );
        f
    }
    fn fake(&self, name: &str, body: &str) {
        let p = self.c.root.join("bin").join(name);
        fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn queue(&self, listed: bool, list: &str) {
        fs::write(
            &self.q,
            format!(
                "[projects.p1]\npath = {}\n[queue]\n{list} = {}\n",
                json!(self.c.project),
                json!(if listed { vec!["p1 901"] } else { vec![] })
            ),
        )
        .unwrap();
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        cmd.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .args(args);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("GH_")
                || name.to_string_lossy().starts_with("GITHUB_")
            {
                cmd.env_remove(name);
            }
        }
        cmd
    }
    fn output(&self, cmd: Command) -> Output {
        run_child(&self.c, cmd, "call")
    }
    fn wait_cmd(&self, flags: &[&str]) -> Command {
        let mut c = self.cmd(&["wait"]);
        c.arg(&self.q).args(["p1", "901"]).args(flags);
        c
    }
    fn wait(&self, flags: &[&str]) -> Output {
        self.output(self.wait_cmd(flags))
    }
    fn run(&self, queue: bool) -> Process {
        let mut cmd = self.cmd(&["run"]);
        cmd.arg(&self.c.project).args(["901", "--worktree"]);
        if queue {
            cmd.arg(format!("--queue={}", self.q.display()));
        }
        Process::spawn(&self.c, cmd, "run")
    }
    fn merged(&self) {
        fs::write(self.c.root.join("merged"), "yes").unwrap();
    }
    fn hold(&self, step: &str) -> File {
        let p = self.d.join("items/p1-901.lock");
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "{\"v\":1,\"pid\":4242,\"project\":\"p1\",\"id\":\"901\",\"areas\":\"a\",\"since\":\"2026-01-05T10:00:00.000Z\"}\n").unwrap();
        let f = OpenOptions::new().read(true).write(true).open(p).unwrap();
        f.try_lock().unwrap();
        self.step(step);
        f
    }
    fn step(&self, step: &str) {
        fs::create_dir_all(self.d.join("steps")).unwrap();
        fs::write(
            self.d.join("steps/p1-901.step"),
            format!("{{\"v\":1,\"pid\":4242,\"step\":\"{step}\"}}\n"),
        )
        .unwrap();
    }
    fn journal(&self, rows: &[Value]) {
        let dir = self.c.project.join(".git/orq");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("journal.jsonl"),
            rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        )
        .unwrap();
    }
    fn no_tools(&self) {
        for name in ["shipcraft", "gh", "codex", "claude"] {
            self.fake(
                name,
                &format!(
                    "printf '%s\\n' '{name}' >> {}\nexit 97",
                    quote(&self.c.root.join("unexpected.calls"))
                ),
            );
        }
        self.fake(
            "git",
            &format!(
                "printf '%s\\n' \"$*\" >> {}\nexec {} \"$@\"",
                quote(&self.c.root.join("git.calls")),
                quote(&self.c.git_program)
            ),
        );
    }
    fn ready_text(&self, number: bool, typed: bool, timeout: Option<u32>) -> String {
        let what = if number {
            "PR #13".into()
        } else {
            format!("the PR of branch {}", mechanical::BRANCH)
        };
        let how = if number {
            "shipcraft merge 13".into()
        } else {
            format!("gh pr view {} gives its number", mechanical::BRANCH)
        };
        format!(
            "p1 901: ready to merge: {what}\nNext: check it and merge it (in {}: {how}), then run shipmaster wait{} p1 901 --after-merge{}\n",
            quote(&self.c.project),
            if typed {
                format!(" {}", self.q.display())
            } else {
                String::new()
            },
            timeout
                .map(|n| format!(" --timeout={n}"))
                .unwrap_or_default()
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // Only pids created by this fixture: never the synthetic lock holder 4242.
        if let Ok(pid) = fs::read_to_string(self.c.root.join("agent.pid"))
            && let Ok(pid) = pid.trim().parse()
        {
            signal(pid, "KILL", true);
            signal(pid, "KILL", false);
        }
        if self.started.get() {
            for path in [self.d.join("queue.lock"), self.d.join("items/p1-901.lock")] {
                if let Ok(s) = fs::read_to_string(path)
                    && let Ok(v) = serde_json::from_str::<Value>(&s)
                    && let Some(pid) = v["pid"].as_u64()
                {
                    signal(pid as u32, "KILL", false);
                }
            }
        }
    }
}
fn result(out: &Output, code: i32, stdout: &str) {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(text(&out.stdout), stdout);
}
fn usage(out: &Output) {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(text(&out.stderr), USAGE);
}
fn row(item: &str, kind: &str, result: Option<&str>) -> Value {
    let mut row = json!({"v":1,"kind":kind,"item":item,"phase":"green","attempt":1,"at":"2026-12-10T10:00:00.000Z","red_commit":null,"lock":null});
    if kind == "start" {
        row["agent"] = json!("claude");
        row["pack"] = json!("none");
        row["model"] = Value::Null;
        row["effort"] = Value::Null;
    }
    if let Some(result) = result {
        row["result"] = json!(result);
        row["exit"] = json!(0);
        row["timed_out"] = json!(false);
        row["session"] = Value::Null;
        row["tokens"] = json!({"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0});
        row["cost_usd"] = Value::Null;
    }
    row
}
fn merged(item: &str) -> Value {
    json!({"v":1,"kind":"merged","item":item,"at":"2026-12-10T11:00:00.000Z","pr":13,"head":mechanical::H,"merge_commit":mechanical::M,"branch":format!("item/{item}-w"),"lock":null})
}

#[test]
fn a_queue_child_is_followed_to_done() {
    let f = Fixture::new("queue-done", true);
    f.started.set(true);
    let start = f.output(f.cmd(&["start", "q.toml"]));
    assert_eq!(start.status.code(), Some(0), "{start:?}");
    let out = f.output(f.cmd(&["wait", "q.toml", "p1", "901", "--timeout=4"]));
    result(&out, 10, &f.ready_text(true, true, Some(4)));
    f.merged();
    let again = text(&out.stdout)
        .lines()
        .nth(1)
        .unwrap()
        .split_once(", then run shipmaster ")
        .unwrap()
        .1;
    // Run exactly the printed shell command, replacing only the binary's lookup.
    let mut shell = f.cmd(&[]);
    shell = {
        let mut c = f.c.clean_command(Path::new("/bin/sh"), &f.c.project);
        c.envs(shell.get_envs().filter_map(|(k, v)| v.map(|v| (k, v))));
        c.arg("-c")
            .arg(format!("{} {again}", quote(Path::new(BIN))));
        c
    };
    result(
        &f.output(shell),
        0,
        "p1 901: done\nNext: nothing; this item is finished\n",
    );
}
#[test]
fn a_run_typed_by_hand_with_a_queue_is_seen() {
    for listed in [false, true] {
        let f = Fixture::new("manual-queue", listed);
        if listed {
            f.queue(true, "later");
        }
        let run = f.run(true);
        until("merge wait", || run.contains("waiting for your merge"));
        if listed {
            fs::create_dir_all(f.d.join("logs")).unwrap();
            let p = f.d.join("logs/p1-901.log");
            fs::write(&p, "shipmaster: pr #99 https://github.com/o/r/pull/99 at aaaaaaa\nshipmaster: waiting for your merge of PR #99\n").unwrap();
            let old = std::time::SystemTime::now() - Duration::from_secs(60);
            File::options()
                .write(true)
                .open(p)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(old))
                .unwrap();
        }
        result(&f.wait(&[]), 10, &f.ready_text(false, true, None));
    }
    let f = Fixture::new("unlisted-lock", false);
    f.no_tools();
    let _held = f.hold("merge_wait");
    fs::create_dir(f.d.join("items/p1-999.lock")).unwrap();
    result(
        &f.wait(&[]),
        10,
        &format!(
            "p1 901: ready to merge: its PR\nNext: check it and merge it (in {}: shipcraft merge with its number), then run shipmaster wait {} p1 901 --after-merge\n",
            quote(&f.c.project),
            f.q.display()
        ),
    );
}
#[test]
fn a_plain_run_is_followed_to_its_end() {
    let f = Fixture::new("plain-run", true);
    let mut run = f.run(false);
    until("plain run first row", || {
        f.tree.join(".git").is_file() && f.c.project.join(".git/orq/journal.jsonl").exists()
    });
    let mut waiter = Process::spawn(&f.c, f.wait_cmd(&[]), "wait");
    until("plain run merge wait", || {
        run.contains("waiting for your merge")
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        waiter.child.try_wait().unwrap().is_none(),
        "wait ended before the merge: {}",
        fs::read_to_string(&waiter.stderr).unwrap()
    );
    f.merged();
    assert_eq!(run.finish().status.code(), Some(0));
    result(
        &waiter.finish(),
        0,
        "p1 901: done\nNext: nothing; this item is finished\n",
    );
}
#[test]
fn a_killed_run_ends_the_wait() {
    for listed in [true, false] {
        for merge_wait in [false, true] {
            let f = Fixture::new("killed", listed);
            if !merge_wait {
                f.fake(
                    "codex",
                    &format!(
                        "printf '%s\\n' \"$$\" > {}\nexec /bin/sleep 300",
                        quote(&f.c.root.join("agent.pid"))
                    ),
                );
            }
            let mut run = f.run(true);
            if merge_wait {
                until("merge wait", || run.contains("waiting for your merge"));
            } else {
                until("agent started", || f.c.root.join("agent.pid").exists());
            }
            signal(run.child.id(), "KILL", false);
            assert!(!run.finish().status.success());
            let (code, first, next) = if merge_wait {
                (
                    11,
                    "needs a person: waits for a person: green ended ok".to_string(),
                    if listed {
                        format!(
                            "shipmaster pending {} shows the evidence and what to do",
                            f.q.display()
                        )
                    } else {
                        format!(
                            "read the output of its shipmaster run, or add \"p1 901\" to now in {} and run shipmaster pending {}",
                            f.q.display(),
                            f.q.display()
                        )
                    },
                )
            } else {
                (
                    12,
                    format!(
                        "stopped: {}; no queue runs on {}",
                        if listed {
                            "can start (resume)"
                        } else {
                            "waits: not in the queue file"
                        },
                        f.q.display()
                    ),
                    if listed {
                        format!(
                            "read {0}/queue.log and {0}/logs/p1-901.log, if they exist, for why it did not start, and fix that; then run shipmaster start {1}",
                            f.d.display(),
                            f.q.display()
                        )
                    } else {
                        format!(
                            "put \"p1 901\" in now in {}, then run shipmaster start {}",
                            f.q.display(),
                            f.q.display()
                        )
                    },
                )
            };
            result(
                &f.wait(&[]),
                code,
                &format!("p1 901: {first}\nNext: {next}\n"),
            );
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot(Vec<(PathBuf, u32, std::time::SystemTime, Option<Vec<u8>>)>);
fn snapshot(root: &Path) -> Snapshot {
    fn visit(p: &Path, out: &mut Vec<(PathBuf, u32, std::time::SystemTime, Option<Vec<u8>>)>) {
        let m = fs::symlink_metadata(p).unwrap();
        let bytes = if m.is_file() {
            Some(fs::read(p).unwrap())
        } else if m.file_type().is_symlink() {
            Some(
                fs::read_link(p)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec(),
            )
        } else {
            None
        };
        out.push((
            p.into(),
            m.permissions().mode(),
            m.modified().unwrap(),
            bytes,
        ));
        if m.is_dir() {
            let mut paths: Vec<_> = fs::read_dir(p)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            paths.sort();
            for p in paths {
                visit(&p, out);
            }
        }
    }
    let mut v = Vec::new();
    visit(root, &mut v);
    Snapshot(v)
}
#[test]
fn it_writes_nothing_and_calls_no_one() {
    let f = Fixture::new("no-writes", true);
    f.no_tools();
    // Done events must survive: gathering queue facts would wrongly remove them.
    f.journal(&[merged("901")]);
    let events = f.d.join("events/p1-901");
    fs::create_dir_all(&events).unwrap();
    fs::write(events.join("keep"), "evidence").unwrap();
    let before = (snapshot(&f.c.project), snapshot(&f.d));
    result(
        &f.wait(&[]),
        0,
        "p1 901: done\nNext: nothing; this item is finished\n",
    );
    assert_eq!((snapshot(&f.c.project), snapshot(&f.d)), before);
    assert!(events.join("keep").exists());
    f.c.git(&[
        "worktree",
        "add",
        "-b",
        mechanical::BRANCH,
        f.tree.to_str().unwrap(),
    ]);
    f.journal(&[
        row("901", "start", None),
        row("901", "end", Some("refused")),
    ]);
    let before = (snapshot(&f.c.project), snapshot(&f.tree), snapshot(&f.d));
    result(
        &f.wait(&[]),
        11,
        &format!(
            "p1 901: needs a person: waits for a person: green ended refused\nNext: shipmaster pending {} shows the evidence and what to do\n",
            f.q.display()
        ),
    );
    assert_eq!(
        (snapshot(&f.c.project), snapshot(&f.tree), snapshot(&f.d)),
        before
    );
    let _held = f.hold("merge_wait");
    let before = (snapshot(&f.c.project), snapshot(&f.tree), snapshot(&f.d));
    for (flag, limit) in [
        ("--timeout=007", Some(7)),
        ("--timeout=0060", None),
        ("--timeout=1440", Some(1440)),
    ] {
        let out = f.output(f.cmd(&["wait", "q.toml", "p1", "901", flag]));
        result(&out, 10, &f.ready_text(false, true, limit));
        assert_eq!(
            (snapshot(&f.c.project), snapshot(&f.tree), snapshot(&f.d)),
            before
        );
    }
    f.step("green");
    let vanishes = f.c.root.join("vanishes");
    fs::create_dir(&vanishes).unwrap();
    fs::remove_file(f.c.root.join("git.calls")).unwrap();
    let mut cmd = f.cmd(&["wait", "../queues/q.toml", "p1", "901"]);
    cmd.current_dir(&vanishes);
    let mut waiter = Process::spawn(&f.c, cmd, "vanishing-wait");
    until("first read's git call", || {
        f.c.root.join("git.calls").exists()
    });
    std::thread::sleep(Duration::from_millis(150));
    fs::remove_dir(&vanishes).unwrap();
    f.step("merge_wait");
    result(&waiter.finish(), 10, &f.ready_text(false, true, None));
    assert!(!f.c.root.join("unexpected.calls").exists());
    assert!(
        !fs::read_to_string(f.c.root.join("git.calls"))
            .unwrap()
            .lines()
            .any(|l| l.split_whitespace().any(|a| a == "fetch"))
    );
}
#[test]
fn the_file_is_found_from_the_project() {
    let f = Fixture::new("discovery", false);
    // queue records the canonical file in the isolated home list.
    assert_eq!(
        f.output(f.cmd(&["queue", "q.toml", "--once"]))
            .status
            .code(),
        Some(0)
    );
    f.queue(true, "now");
    f.no_tools();
    let _held = f.hold("merge_wait");
    let mut found = f.cmd(&["wait", "p1", "901"]);
    found.current_dir(&f.c.project);
    result(
        &f.output(found),
        10,
        &format!(
            "p1 901: ready to merge: its PR\nNext: check it and merge it (in {}: shipcraft merge with its number), then run shipmaster wait p1 901 --after-merge\n",
            quote(&f.c.project)
        ),
    );
    for marker in ["SHIPMASTER_SESSION", "ORQ_SESSION"] {
        for value in ["x", ""] {
            let mut found = f.cmd(&["wait", "p1", "901"]);
            found.current_dir(&f.c.project).env(marker, value);
            usage(&f.output(found));
            let mut typed = f.wait_cmd(&[]);
            typed.env(marker, value);
            let out = f.output(typed);
            assert_eq!(out.status.code(), Some(10), "{out:?}");
            assert!(out.stderr.is_empty());
        }
    }
}
#[test]
fn usage_and_refusals() {
    let f = Fixture::new("usage", true);
    f.no_tools();
    for args in [
        vec![],
        vec!["x"],
        vec!["a", "b", "c", "d"],
        vec!["q.toml", "p1", "bad-id"],
        vec!["q.toml", "p1", "901", "--after-merge", "--after-merge"],
        vec!["q.toml", "p1", "901", "--timeout=2", "--timeout=3"],
        vec!["q.toml", "p1", "901", "--other"],
        vec!["q.toml", "p1", "901", "--json"],
    ] {
        let mut cmd = f.cmd(&["wait"]);
        cmd.args(args);
        usage(&f.output(cmd));
    }
    for number in ["", "0", "1441", "+5", "4m", "999999999999999999999999999"] {
        usage(&f.wait(&[&format!("--timeout={number}")]));
    }
    let mut cmd = f.wait_cmd(&[]);
    cmd.arg(std::ffi::OsString::from_vec(vec![b'-', 0xff]));
    usage(&f.output(cmd));
    let not_utf8 = std::ffi::OsString::from_vec(vec![b'x', 0xff]);
    let mut cmd = f.cmd(&["wait", "q.toml"]);
    cmd.arg(&not_utf8).arg("901");
    let actual = f.output(cmd);
    let mut control = f.cmd(&["queue"]);
    control.arg(&not_utf8);
    let expected = f.output(control);
    assert_eq!(actual.status.code(), Some(1));
    assert_eq!(
        (actual.stdout, actual.stderr),
        (expected.stdout, expected.stderr)
    );
    // File-reader refusals retain their existing text and code.
    let missing = f.q.with_file_name("missing.toml");
    let mut cmd = f.cmd(&["wait"]);
    cmd.arg(&missing).args(["p1", "901"]);
    let actual = f.output(cmd);
    let mut control = f.cmd(&["status"]);
    control.arg(&missing);
    let expected = f.output(control);
    assert_eq!(
        (actual.status.code(), actual.stdout, actual.stderr),
        (expected.status.code(), expected.stdout, expected.stderr)
    );
    for project in ["p2", "p0"] {
        let path = f.c.root.join(project);
        f.c.init_at(&path);
        f.c.git_ok(&path, &["commit", "--allow-empty", "-m", "baseline"]);
    }
    fs::write(
        &f.q,
        format!(
            "[projects.p1]\npath = {}\n[projects.p2]\npath = {}\n[projects.p0]\npath = {}\n",
            json!(f.c.project),
            json!(f.c.root.join("p2")),
            json!(f.c.root.join("p0"))
        ),
    )
    .unwrap();
    let cmd = f.cmd(&["wait", "q.toml", "missing", "901"]);
    let unknown = f.output(cmd);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(unknown.stdout.is_empty());
    assert_eq!(
        text(&unknown.stderr),
        format!(
            "shipmaster refused: project missing is not in queue file {0}\nWhy: shipmaster wait follows an item of a project the queue file names, and it names p0, p1, p2\nNext: name one of its projects, or add missing to the queue file\n",
            f.q.display()
        )
    );
    let lock_path = f.d.join("items/missing-901.lock");
    fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
    fs::write(&lock_path, "{\"v\":1,\"pid\":4242,\"project\":\"missing\",\"id\":\"901\",\"areas\":\"*\",\"since\":\"2026-01-05T10:00:00.000Z\"}\n").unwrap();
    let held = OpenOptions::new()
        .read(true)
        .write(true)
        .open(lock_path)
        .unwrap();
    held.try_lock().unwrap();
    let again = f.output(f.cmd(&["wait", "q.toml", "missing", "901"]));
    assert_eq!(
        (again.status.code(), again.stdout, again.stderr),
        (unknown.status.code(), unknown.stdout, unknown.stderr)
    );
    drop(held);
    fs::create_dir_all(f.d.join("queue.lock")).unwrap();
    let out = f.wait(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        format!(
            "shipmaster refused: the queue lock of {0} cannot be read\nWhy: cannot read {1}/queue.lock: not a regular file\nNext: fix what the Why line says (shipmaster keeps its queue lock in {1}), then run shipmaster wait again\n",
            f.q.display(),
            f.d.display()
        )
    );
    assert!(!f.c.root.join("unexpected.calls").exists());
}
