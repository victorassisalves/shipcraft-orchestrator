include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-901-readme-word.md";
const BRANCH: &str = "item/901-readme-word";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn record(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$@\" >> {}\n",
        quote(&c.root.join(format!("{name}.calls")))
    )
}
fn agent_record(c: &Case, name: &str) -> String {
    format!(
        "{}printf 'run\\n' >> {}\n",
        record(c, name),
        quote(&c.root.join(format!("{name}.runs")))
    )
}
fn git_guard(c: &Case) -> String {
    format!(
        "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
        quote(&c.project)
    )
}
fn codex_result() -> String {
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
const TITLE: &str = "Fix a word in the README (0.1 Pilot)";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
fn pr_script(c: &Case) -> String {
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
        quote(&c.project),
        quote(&c.root.join("pr-body.txt"))
    )
}
fn gh_fake(c: &Case) {
    let second = "pr-view-13-merged.json";
    let status = "status-68d2538-success.json";
    let ready = String::new();
    c.script(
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
            git_guard(c),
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
fn command(c: &Case) -> Command {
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
    for name in [
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "GITHUB_ENTERPRISE_TOKEN",
        "GH_HOST",
        "GH_REPO",
        "GH_CONFIG_DIR",
    ] {
        cmd.env_remove(name);
    }
    cmd
}
fn invoke(c: &Case) -> Output {
    command(c).output().unwrap()
}
fn lines(p: &[String]) -> String {
    format!("{}\n", p.join("\n"))
}
fn read(c: &Case, name: &str) -> String {
    fs::read_to_string(c.root.join(name)).unwrap()
}
fn tmp_empty(c: &Case) {
    assert!(fs::read_dir(c.root.join("tmp")).unwrap().next().is_none());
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
}
impl<'a> Guard<'a> {
    fn start(c: &'a Case) -> Self {
        let child = command(c)
            .stdout(fs::File::create(c.root.join("stdout")).unwrap())
            .stderr(fs::File::create(c.root.join("stderr")).unwrap())
            .process_group(0)
            .spawn()
            .unwrap();
        Self {
            c,
            child,
            reaped: false,
        }
    }
    fn running(&mut self, label: &str) {
        match self.child.try_wait().expect(concat!("try_wait ", me!())) {
            None => {}
            Some(status) => {
                self.reaped = true;
                panic!("{label}: {me} exited early: {status}", me = me!());
            }
        }
    }
    fn ready(&mut self, name: &str) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            self.running(name);
            if let Some(pid) = pid_at(&self.c.root.join(format!("{name}.ready"))) {
                return pid;
            }
            assert!(Instant::now() < deadline, "{name}: ready deadline");
            thread::sleep(Duration::from_millis(50));
        }
    }
    fn signal(&mut self, signal: &str, group: bool) {
        self.running(signal);
        let pid = self.child.id();
        let target = if group {
            format!("-{pid}")
        } else {
            pid.to_string()
        };
        let args = if group {
            vec!["-s", signal, "--", &target]
        } else {
            vec!["-s", signal, &target]
        };
        assert!(kill(self.c, &args), "send {signal}");
    }
    fn finish(
        &mut self,
        deadline: Instant,
        kill_own_group: bool,
    ) -> (std::process::ExitStatus, String, String, Instant) {
        let status = loop {
            if let Some(status) = self.child.try_wait().expect(concat!("try_wait ", me!())) {
                self.reaped = true;
                // The no-session fake still owns this group: kill before any assertion.
                if kill_own_group {
                    kill(
                        self.c,
                        &["-s", "KILL", "--", &format!("-{}", self.child.id())],
                    );
                }
                break status;
            }
            assert!(Instant::now() < deadline, "{me} exit deadline", me = me!());
            thread::sleep(Duration::from_millis(50));
        };
        let exited = Instant::now();
        // Files avoid waiting on pipes still held by an orphan in a failing RED.
        let stdout = fs::read_to_string(self.c.root.join("stdout")).unwrap();
        let stderr = fs::read_to_string(self.c.root.join("stderr")).unwrap();
        (status, stdout, stderr, exited)
    }
    fn gone(&mut self, pid: u32, exited: Instant) {
        loop {
            if !kill(self.c, &["-0", &pid.to_string()]) {
                return;
            }
            assert!(
                exited.elapsed() < Duration::from_secs(5),
                "agent pid {pid} remains"
            );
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
    }
}

fn prepare(c: &Case, mode: &str) {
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
    c.script(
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
            pr_script(c)
        ),
    );
    for name in ["claude", "codex"] {
        let active = (mode == "files" && name == "codex") || (mode != "files" && name == "claude");
        let body = if !active {
            "exit 97\n".into()
        } else {
            let change = match mode {
                "committed" => "printf 'the word\\n' > README.md\ngit add --all || exit 97\ngit commit -q -m 'docs: fix a word in the README' || exit 97\n".into(),
                "files" => "printf 'the word\\n' > README.md\n".into(),
                "lock" => format!("/bin/mkdir -p tests\nprintf 'test\\n' > 'tests/new case.rs'\n{} red >/dev/null 2>&1 || exit 97\ngit add --all || exit 97\ngit commit -q -m 'test: RED by the fake claude' || exit 97\n",quote(&c.root.join("bin/shipcraft"))),
                "interrupt" => format!("printf 'the word\\n' > README.md\n( /bin/sleep 3; printf late > {} ) &\nprintf '%s\\n' \"$$\" > {}\nexec /bin/sleep 300\n",quote(&c.root.join("claude.marker")),quote(&c.root.join("claude.ready"))),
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
        c.script(
            name,
            &format!("{}{}{}", git_guard(c), agent_record(c, name), body),
        );
    }
    fs::create_dir(c.root.join("tmp")).unwrap();
    gh_fake(c);
}
fn prefix() -> Vec<String> {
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
fn expected(c: &Case, files: bool) -> Vec<String> {
    let g = c.git(&["rev-parse", "HEAD"]);
    let mut p = prefix();
    if files {
        p[3] = concat!(me!(), ": green started: codex (gpt-6.1-sol, effort medium)").into();
        p.push(concat!(me!(), ": commit: chore: mechanical change for item 901").into());
    }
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
fn recovery() -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
    )
}
fn lane_next() -> String {
    format!(
        "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH}, move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on main) and run {me} run again",
        me = me!()
    )
}
fn success(c: &Case, files: bool) {
    let out = invoke(c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(text(&out.stdout), lines(&expected(c, files)));
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "1");
    assert_eq!(
        c.git(&["log", "-1", "--format=%s"]),
        if files {
            "chore: mechanical change for item 901"
        } else {
            "docs: fix a word in the README"
        }
    );
    assert_eq!(c.git(&["show", "HEAD:README.md"]), "the word");
    assert!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
            .is_empty()
    );
    let (used, unused) = if files {
        ("codex", "claude")
    } else {
        ("claude", "codex")
    };
    assert_eq!(read(c, &format!("{used}.runs")), "run\n");
    assert!(!c.root.join(format!("{unused}.runs")).exists());
    tmp_empty(c);
}
#[test] // AC 11
fn claude_mechanical_commit_reaches_owner_merge_with_chore_title_and_no_lock() {
    let c = Case::new("mechanical-committed");
    prepare(&c, "committed");
    success(&c, false);
    let g = c.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        read(&c, "gh.calls"),
        format!(
            "pr\nview\n{BRANCH}\n--json\nnumber,state,headRefOid,mergeCommit,url\napi\nrepos/{{owner}}/{{repo}}/commits/{g}/status?per_page=100\npr\nview\n13\n--json\nnumber,state,headRefOid,mergeCommit,url\n"
        )
    );
    let calls = read(&c, "shipcraft.calls");
    let v: Vec<_> = calls.lines().collect();
    assert_eq!(v.len(), 7);
    assert_eq!(
        &v[..6],
        [
            "status",
            "status",
            "pr",
            "--title",
            &format!("chore: item 901, {TITLE}"),
            "--body"
        ]
    );
    assert!(Path::new(v[6]).is_absolute());
    assert!(!Path::new(v[6]).exists());
    assert_eq!(
        read(&c, "pr-body.txt"),
        format!(
            "Item 901: {TITLE}\n\nItem file: {ITEM}\nLane: mechanical (AGENTS.md): no RED and no lock; the suite runs once, in shipcraft pr's CI.\nOpened by {me} run on {BRANCH}. {me} never merges; the owner does (ADR-009).\n",
            me = me!()
        )
    );
    assert_eq!(c.git(&["diff", "--name-only", "main", "HEAD"]), "README.md");
    let locks = c.project.join(".shipcraft/locks");
    assert!(
        !locks.exists()
            || !fs::read_dir(locks).unwrap().any(|e| e
                .unwrap()
                .path()
                .extension()
                .is_some_and(|ext| ext == "json"))
    );
}
#[test] // AC 12
fn codex_mechanical_files_get_orq_commit_without_a_red_session() {
    let c = Case::new("mechanical-files");
    prepare(&c, "files");
    success(&c, true);
}
#[test] // AC 13
fn mechanical_session_opening_a_lock_is_refused_before_pr() {
    let c = Case::new("mechanical-lock");
    prepare(&c, "lock");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let mut want = prefix();
    want.push(concat!(me!(), ": green final message:").into());
    want.extend([
        concat!(me!(), ": > The GREEN for item 900 is committed, and its lock is closed."),
        concat!(me!(), ": >"),
        concat!(me!(), ": > I changed only `crates/orq-core/src/lib.rs`: `gate_echo(x)` now returns `x.saturating_add(1)`, so `gate_echo(255)` stays 255. `cargo nextest run -p orq-core` passed 44 of 44 tests. The commit hook then ran all 52 locked cases, and they all passed."),
        concat!(me!(), ": >"),
        concat!(me!(), ": > There are two commits. `6b8aa31` is the GREEN commit (`feat(core): gate_echo for item 900`). The post-commit hook added `041569d` on top of it to close `.shipcraft/locks/66a3beb6a1da.json`, and that is where the branch now points."),
        concat!(me!(), ": >"),
        concat!(me!(), ": > 6b8aa31 (lock closed in 041569d, now HEAD) — shipcraft: open locks: none"),
    ].map(String::from));
    assert_eq!(text(&out.stdout), lines(&want));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: the green session changed {LOCK} on a mechanical item\nWhy: a mechanical change opens no lock; a change that needs a RED is a behavior change\n{}\n",
            lane_next(),
            me = me!()
        )
    );
    assert_eq!(read(&c, "shipcraft.calls"), "status\nred\n");
    assert!(!c.root.join("gh.calls").exists());
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "1");
}
#[test] // AC 14
fn interrupted_mechanical_session_stops_group_and_keeps_uncommitted_files() {
    let c = Case::new("mechanical-interrupt");
    prepare(&c, "interrupt");
    let mut guard = Guard::start(&c);
    let pid = guard.ready("claude");
    let deadline = Instant::now() + Duration::from_secs(15);
    guard.signal("INT", false);
    let (status, stdout, stderr, exited) = guard.finish(deadline, false);
    assert_eq!(status.code(), Some(130));
    assert_eq!(stdout, lines(&prefix()[..4]));
    assert_eq!(
        stderr,
        format!(
            "{me} refused: {me} run was interrupted\nWhy: {me} got SIGINT during the green session (claude) and stopped that session's process group\n{}\n",
            recovery(),
            me = me!()
        )
    );
    guard.gone(pid, exited);
    thread::sleep(Duration::from_secs(5));
    assert!(!c.root.join("claude.marker").exists());
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "0");
    let out = c.git_at(
        &c.project,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    );
    assert!(out.status.success());
    assert_eq!(out.stdout, b" M README.md\0");
    assert_eq!(read(&c, "shipcraft.calls"), "status\n");
    assert!(!c.root.join("gh.calls").exists());
    tmp_empty(&c);
}
