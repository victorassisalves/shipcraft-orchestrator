#![allow(dead_code)] // Setup copied from run_worktree.rs.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_core::Timestamp;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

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
fn run_child(c: &Case, cmd: Command, name: &'static str) -> Output {
    Guard::start(c, cmd, name).finish()
}
fn read_rows(c: &Case) -> Vec<Value> {
    let path = c.project.join(".git/orq/journal.jsonl");
    let text = fs::read_to_string(path).expect("attempt journal must exist");
    assert!(text.ends_with('\n'));
    text.lines()
        .map(|line| {
            let row: Value = serde_json::from_str(line).unwrap();
            assert!(row.is_object());
            assert!(
                Timestamp::parse(row["at"].as_str().expect("row time")).is_some(),
                "{row}"
            );
            row
        })
        .collect()
}
fn start_row(item: &str, phase: &str, at: &Value) -> Value {
    let red = phase == "red";
    json!({"v":1,"kind":"start","item":item,"phase":phase,"attempt":1,"agent":if red{"codex"}else{"claude"},"model":if red{Some("gpt-6.1-sol")}else{None},"effort":if red{Some("medium")}else{None},"at":at,"pack":"none","red_commit":null,"lock":null})
}
fn end_row(item: &str, phase: &str, at: &Value, interrupted: bool) -> Value {
    let red = phase == "red";
    json!({"v":1,"kind":"end","item":item,"phase":phase,"attempt":1,"at":at,"result":if interrupted{"interrupted"}else{"ok"},"exit":if interrupted{None}else{Some(0)},"timed_out":false,"session":if interrupted{None}else{Some("00000000-0000-0000-0000-000000000000")},"tokens":if interrupted{json!({"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0})}else if red{json!({"input":181037,"cache_read":154368,"cache_write":0,"output":868,"reasoning":143})}else{json!({"input":10,"cache_read":309274,"cache_write":62569,"output":1010,"reasoning":59})},"cost_usd":if interrupted||red{None}else{Some(0.5826468)},"red_commit":null,"lock":null})
}
use mechanical::BRANCH as B;
fn w(c: &Case) -> std::path::PathBuf {
    c.root.join("project with spaces.orq/item-901")
}
fn command(c: &Case) -> Command {
    let mut cmd = mechanical::command(c);
    cmd.arg("--worktree");
    cmd
}
fn invoke(c: &Case) -> Output {
    run_child(c, command(c), "run")
}
fn personal(c: &Case) -> String {
    let base = c.git(&["rev-parse", "HEAD"]);
    c.write("README.md", "the person's edit\n");
    c.write("scratch.txt", "mine\n");
    base
}
fn untouched(c: &Case, base: &str) {
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert_eq!(c.git(&["rev-parse", "HEAD"]), base);
    assert_eq!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"]),
        " M README.md\n?? scratch.txt"
    );
    assert_eq!(
        fs::read(c.project.join("README.md")).unwrap(),
        b"the person's edit\n"
    );
    assert_eq!(fs::read(c.project.join("scratch.txt")).unwrap(), b"mine\n");
}
fn removed(c: &Case) {
    assert!(!w(c).exists());
    assert!(!w(c).parent().unwrap().exists());
    assert_eq!(
        c.git(&["worktree", "list", "--porcelain"])
            .lines()
            .filter(|l| l.starts_with("worktree "))
            .count(),
        1
    );
}
fn created(c: &Case) -> String {
    format!(
        "{me}: worktree {} created for {B} from main",
        w(c).display(),
        me = me!()
    )
}
fn removed_line(c: &Case) -> String {
    format!(
        "{me}: worktree {} removed; {B} stays",
        w(c).display(),
        me = me!()
    )
}
fn kept_line(c: &Case) -> String {
    let w = w(c);
    let w = w.display();
    let p = c.project.display();
    format!(
        "{me}: worktree {w} kept for {B}; run the Next line's commands in {w} (git switch main fails there), then go on with {me} run {p} 901 --worktree; to start over, once no {me} run or session uses it: git worktree remove {w} && git branch -D {B} (this drops every commit on {B})",
        me = me!()
    )
}
fn succeeded(out: &Output, want: &[String]) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(text(&out.stdout), mechanical::lines(want));
}
fn no_runs(c: &Case) {
    for n in ["claude.runs", "codex.runs"] {
        assert!(!c.root.join(n).exists(), "{n}");
    }
}

#[test] // Criterion 18.
fn zero_wait_keeps_worktree_and_all_personal_changes() {
    let c = Case::new("worktree-zero-wait");
    mechanical::prepare(&c, "committed", &w(&c));
    let base = personal(&c);
    let path = c.root.join("bin/gh");
    let s = fs::read_to_string(&path).unwrap();
    assert_eq!(s.matches("pr-view-13-merged.json").count(), 1);
    fs::write(
        path,
        s.replace("pr-view-13-merged.json", "pr-view-13-open-made.json"),
    )
    .unwrap();
    let mut cmd = command(&c);
    cmd.arg("--merge-wait=0");
    let start = Instant::now();
    let out = run_child(&c, cmd, "run");
    assert!(start.elapsed() < Duration::from_secs(25));
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let stdout = text(&out.stdout);
    assert_eq!(stdout.lines().next().unwrap(), created(&c));
    assert_eq!(stdout.lines().last().unwrap(), kept_line(&c));
    let stderr = text(&out.stderr);
    assert_eq!(stderr.lines().count(), 3);
    assert_eq!(
        stderr.lines().next().unwrap(),
        concat!(me!(), " refused: PR #13 was not merged within 0 min")
    );
    assert!(w(&c).exists());
    assert_eq!(
        fs::read_to_string(c.root.join("gh.views")).unwrap(),
        "view\nview\n"
    );
    untouched(&c, &base);
}
