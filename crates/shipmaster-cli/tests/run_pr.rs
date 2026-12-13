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
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";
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
fn green_file() -> &'static str {
    "/bin/mkdir -p 'crates/demo/src'\nprintf 'GREEN code\\n' > 'crates/demo/src/green.rs'\n"
}
fn prepare(c: &Case, mode: &str) {
    c.init();

    let config = include_str!("fixtures/shipcraft.toml");
    c.write(".shipcraft.toml", config);
    c.write(ITEM, include_str!("fixtures/item-002-rounds-and-sha.md"));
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
            pr_script(c, mode)
        ),
    );
    c.script(
        "codex",
        &format!(
            r#"{}{}case "$*" in
*'You are the GREEN session.'*)
{};;
esac
/bin/mkdir -p 'crates/demo/tests'
printf 'RED test\n' > 'crates/demo/tests/red case.rs'
{}
"#,
            git_guard(c),
            agent_record(c, "codex"),
            "exit 97\n",
            codex_result()
        ),
    );
    c.script("claude", &format!("{}{}{}git add --all || exit 97\ngit commit -q -m 'feat: GREEN by the fake claude' || exit 97\n/bin/cp {} '{LOCK}' || exit 97\ngit add -- '{LOCK}' || exit 97\ngit commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97\n/bin/cat {}\nexit 0\n", git_guard(c), agent_record(c,"claude"), green_file(), quote(&fixture("lock-closed.json")), quote(&fixture("claude-green-result.json"))));
    fs::create_dir(c.root.join("tmp")).unwrap();
    gh_fake(c, mode);
}

const TITLE: &str = "CI and review rounds, tied to the commit SHA (0.1 Pilot)";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
const C: &str = "shipcraft refused: PR #8 is not ready: review requested changes\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again";
fn pr_script(c: &Case, mode: &str) -> String {
    let end = if mode == "pr-signal" {
        format!(
            "printf '%s\\n' \"$$\" > {}\nexec /bin/sleep 300",
            quote(&c.root.join("shipcraft.ready"))
        )
    } else if mode == "review" {
        format!(
            "/usr/bin/sed '$d' {} | /usr/bin/sed '$d' | /usr/bin/sed '$d'\n/bin/cat {} >&2\nexit 1",
            quote(&fixture("shipcraft-pr-changes-requested.txt")),
            quote(&c.root.join("pr-refusal.txt"))
        )
    } else {
        format!(
            "/bin/cat {}\nexit 0",
            quote(&fixture("shipcraft-pr-approve.txt"))
        )
    };
    fs::write(c.root.join("pr-refusal.txt"), format!("{C}\n")).unwrap();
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
fn gh_fake(c: &Case, mode: &str) {
    let second = if mode == "closed" {
        "pr-view-13-closed-made.json"
    } else if mode == "wait-signal" {
        "pr-view-13-open-made.json"
    } else {
        "pr-view-13-merged.json"
    };
    let status = if mode == "review" {
        "status-d3ac435-review-failure.json"
    } else {
        "status-68d2538-success.json"
    };
    let ready = if mode == "wait-signal" {
        format!(
            "printf '%s\\n' \"$$\" > {}",
            quote(&c.root.join("gh.ready"))
        )
    } else {
        String::new()
    };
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
    .args(["run", c.project.to_str().unwrap(), "002"]);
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
fn base_lines() -> Vec<String> {
    vec![
        format!("{me}: item 002: {TITLE}", me = me!()),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        concat!(me!(), ": red started: codex (gpt-6.1-sol, effort medium)").into(),
        concat!(me!(), ": red ended: exit 0").into(),
        format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: RED for item 002").into(),
        format!("{me}: red committed: lock {LOCK}", me = me!()),
        concat!(me!(), ": green started: claude").into(),
        concat!(me!(), ": green ended: exit 0").into(),
        format!("{me}: green committed: lock {LOCK} closed", me = me!()),
        format!(
            "{me}: shipcraft pr started: feat: item 002, {TITLE}",
            me = me!()
        ),
    ]
}
fn waiting() -> String {
    format!(
        "{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges",
        me = me!()
    )
}
fn approved(c: &Case) -> Vec<String> {
    let g = c.git(&["rev-parse", "HEAD"]);
    let mut p = base_lines();
    p.extend([
        concat!(me!(), ": shipcraft pr ended: exit 0").into(),
        format!("{me}: pr #13 {U} at {g}", me = me!()),
        format!(
            "{me}: ci passed at {g}: on this machine: CI passed",
            me = me!()
        ),
        format!(
            "{me}: review approved at {g}: on this machine: APPROVE, Blocking 0 (codex)",
            me = me!()
        ),
        waiting(),
    ]);
    p
}
fn lines(p: &[String]) -> String {
    format!("{}\n", p.join("\n"))
}
fn read(c: &Case, name: &str) -> String {
    fs::read_to_string(c.root.join(name)).unwrap()
}
fn no_writes(c: &Case) {
    for name in ["gh.calls", "shipcraft.calls"] {
        for s in read(c, name).lines() {
            assert!(
                ![
                    "merge", "create", "edit", "close", "--merge", "-X", "--method"
                ]
                .contains(&s),
                "{name}: {s}"
            );
        }
    }
}
fn tmp_empty(c: &Case) {
    assert!(fs::read_dir(c.root.join("tmp")).unwrap().next().is_none());
}
#[test] // AC 18
fn approved_pr_waits_for_owner_merge_and_never_runs_a_merge_command() {
    let c = Case::new("pr-approved");
    prepare(&c, "approved");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let mut p = approved(&c);
    p.extend([
        format!("{me}: merged {M}", me = me!()),
        concat!(me!(), ": done: item 002").into(),
    ]);
    assert_eq!(text(&out.stdout), lines(&p));
    let g = c.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        read(&c, "gh.calls"),
        format!(
            "pr\nview\n{BRANCH}\n--json\nnumber,state,headRefOid,mergeCommit,url\napi\nrepos/{{owner}}/{{repo}}/commits/{g}/status?per_page=100\npr\nview\n13\n--json\nnumber,state,headRefOid,mergeCommit,url\n"
        )
    );
    let calls = read(&c, "shipcraft.calls");
    let v: Vec<_> = calls.lines().collect();
    assert_eq!(
        &v[..8],
        [
            "status",
            "red",
            "status",
            "status",
            "pr",
            "--title",
            &format!("feat: item 002, {TITLE}"),
            "--body"
        ]
    );
    assert_eq!(v.len(), 9);
    assert!(!Path::new(v[8]).exists());
    assert_eq!(
        read(&c, "pr-body.txt"),
        format!(
            "Item 002: {TITLE}\n\nItem file: {ITEM}\nOpened by {me} run on {BRANCH}. {me} never merges; the owner does (ADR-009).\n",
            me = me!()
        )
    );
    assert_eq!(c.git(&["branch", "--show-current"]), BRANCH);
    assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "3");
    assert!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
            .is_empty()
    );
    tmp_empty(&c);
    no_writes(&c);
}
#[test] // AC 19
fn review_changes_requested_quote_shipcraft_and_stop_before_wait() {
    let c = Case::new("pr-review");
    prepare(&c, "review");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let g = c.git(&["rev-parse", "HEAD"]);
    let mut p = base_lines();
    p.extend([
        concat!(me!(), ": shipcraft pr ended: refused").into(),
        format!("{me}: pr #13 {U} at {g}", me = me!()),
        format!(
            "{me}: ci passed at {g}: on this machine: CI passed",
            me = me!()
        ),
        concat!(me!(), ": shipcraft pr refused:").into(),
    ]);
    p.extend(C.lines().map(|s| format!("{me}: > {s}", me = me!())));
    p.push(format!("{me}: review requested changes at {g}: on this machine: CHANGES REQUESTED, Blocking 1 (codex) (round 1 of 2)", me = me!()));
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: gh pr view failed\nWhy: exit 97\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
            me = me!()
        )
    );
    assert_eq!(read(&c, "gh.views"), "view\n");
    let calls = read(&c, "gh.calls");
    let calls: Vec<_> = calls.lines().collect();
    assert_eq!(
        &calls[calls.len() - 5..],
        ["pr", "view", "13", "--json", "comments"]
    );
    assert_eq!(read(&c, "claude.runs"), "run\n");
    tmp_empty(&c);
    no_writes(&c);
}
#[test] // AC 20
fn closed_pr_refuses_after_waiting_line_without_a_merge() {
    let c = Case::new("pr-closed");
    prepare(&c, "closed");
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(text(&out.stdout), lines(&approved(&c)));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: PR #13 was closed without a merge\nWhy: gh pr view 13 says CLOSED and gives no merge commit\nNext: reopen it at {U} and merge it yourself with shipcraft merge 13, or start the item over as AGENTS.md says; {me} run does not resume\n",
            me = me!()
        )
    );
    assert_eq!(read(&c, "gh.views"), "view\nview\n");
    tmp_empty(&c);
    no_writes(&c);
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

#[test] // AC 21
fn signals_in_merge_wait_and_shipcraft_pr_preserve_pr_guidance() {
    for mode in ["wait-signal", "pr-signal"] {
        let c = Case::new(mode);
        prepare(&c, mode);
        let mut guard = Guard::start(&c);
        let pid = guard.ready(if mode == "wait-signal" {
            "gh"
        } else {
            "shipcraft"
        });
        if mode == "wait-signal" {
            guard.gone(pid, Instant::now());
        }
        let deadline = Instant::now() + Duration::from_secs(15);
        guard.signal(if mode == "wait-signal" { "INT" } else { "TERM" }, false);
        let (status, stdout, stderr, _) = guard.finish(deadline, mode == "pr-signal");
        assert_eq!(
            status.code(),
            Some(if mode == "wait-signal" { 130 } else { 143 }),
            "{mode}"
        );
        if mode == "wait-signal" {
            assert_eq!(stdout, lines(&approved(&c)));
            assert_eq!(
                stderr,
                format!(
                    "{me} refused: {me} run was interrupted\nWhy: {me} got SIGINT after shipcraft pr opened PR #13\nNext: PR #13 stays open at {U}; merge it yourself with shipcraft merge 13 once shipcraft/ci and shipcraft/review pass at its head, or start a review round as AGENTS.md says; {me} never merges\n",
                    me = me!()
                )
            );
            assert_eq!(read(&c, "gh.views"), "view\nview\n");
        } else {
            assert_eq!(stdout, lines(&base_lines()));
            assert_eq!(
                stderr,
                format!(
                    "{me} refused: {me} run was interrupted\nWhy: {me} got SIGTERM while shipcraft pr ran on {BRANCH}\nNext: check whether shipcraft pr still runs and gh pr view {BRANCH}, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
                    me = me!()
                )
            );
            assert!(!c.root.join("gh.calls").exists());
        }
    }
}
