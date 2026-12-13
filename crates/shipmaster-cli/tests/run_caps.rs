#![allow(dead_code)] // Locked resume helpers copied unchanged for process isolation.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_core::Timestamp;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

mod behavior {
    use super::{run_child, support::*};
    use std::fs;
    use std::path::Path;
    use std::process::{Command, Output};
    pub(super) const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
    pub(super) const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
    pub(super) const BRANCH: &str = "item/002-rounds-and-sha";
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
    pub(super) fn git_guard(c: &Case) -> String {
        format!(
            "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
            quote(&c.project)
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
    pub(super) fn green_file() -> &'static str {
        "/bin/mkdir -p 'crates/demo/src'\nprintf 'GREEN code\\n' > 'crates/demo/src/green.rs'\n"
    }
    pub(super) fn prepare(c: &Case, mode: &str) {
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

    pub(super) const TITLE: &str = "CI and review rounds, tied to the commit SHA (0.1 Pilot)";
    pub(super) const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
    pub(super) const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
    pub(super) const H: &str = "68d2538787714139583150e290eeaac5d4742506";
    pub(super) const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
    pub(super) const C: &str = "shipcraft refused: PR #8 is not ready: review requested changes\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again";
    pub(super) fn pr_script(c: &Case, mode: &str) -> String {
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
    pub(super) fn gh_fake(c: &Case, mode: &str) {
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
    pub(super) fn invoke(c: &Case) -> Output {
        run_child(c, command(c), "run")
    }
    pub(super) fn base_lines() -> Vec<String> {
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
    pub(super) fn waiting() -> String {
        format!(
            "{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges",
            me = me!()
        )
    }
    pub(super) fn approved(c: &Case) -> Vec<String> {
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
    pub(super) fn lines(p: &[String]) -> String {
        format!("{}\n", p.join("\n"))
    }
    pub(super) fn read(c: &Case, name: &str) -> String {
        fs::read_to_string(c.root.join(name)).unwrap()
    }
    pub(super) fn no_writes(c: &Case) {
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
    pub(super) fn tmp_empty(c: &Case) {
        assert!(fs::read_dir(c.root.join("tmp")).unwrap().next().is_none());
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
use behavior::{BRANCH, C, D, H, LOCK, M, TITLE, U};
const LIVE_HEAD: &str = "75c47c9c3e5d5b2a5c73c5b8edf799d552dfd416";
const CI_DESC: &str = "on this machine: shipcraft ci failed (exit code 1)";
const REVIEW_DESC: &str = "on this machine: CHANGES REQUESTED, Blocking 1 (codex)";
const CI_REFUSAL: &str = "shipcraft refused: PR #13 is not ready: CI failed\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again";
fn insert(c: &Case, program: &str, marker: &str, text: &str) {
    let p = c.root.join("bin").join(program);
    let s = fs::read_to_string(&p).unwrap();
    assert_eq!(s.matches(marker).count(), 1, "{program} marker");
    fs::write(p, s.replacen(marker, &format!("{text}{marker}"), 1)).unwrap();
}
fn wait_session(c: &Case) -> String {
    format!(
        "n=0\nwhile [ ! -s {} ]; do n=$((n+1)); [ \"$n\" -le 200 ] || exit 97; /bin/sleep 0.05; done\n",
        quote(&c.project.join(".git/orq/session.json"))
    )
}
fn sleep_ready(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$$\" > {}\nexec /bin/sleep 300\n",
        quote(&c.root.join(format!("{name}.ready")))
    )
}
fn prepare_fix(c: &Case, mode: &str) {
    behavior::prepare(c, "approve");
    // Keep the item-009 RED and GREEN fakes, adding only the prescribed FIX branch.
    let action = if mode == "fix-signal" {
        format!("{}{}", wait_session(c), sleep_ready(c, "claude"))
    } else {
        let protected = if mode == "protected" {
            "printf 'changed test\\n' >> 'crates/demo/tests/red case.rs'\ngit add --all || exit 97\ngit commit -q -m 'test: changed by fake fix' || exit 97\n"
        } else {
            ""
        };
        format!(
            "{protected}printf 'fix code\\n' > crates/demo/src/fix.rs\ngit add --all || exit 97\ngit commit -q -m 'fix: by the fake claude' || exit 97\n/bin/cat {}\nexit 0\n",
            quote(&fixture("claude-green-result.json"))
        )
    };
    let fix_branch = format!(
        r#"last=
for arg in "$@"; do last=$arg; done
case "$last" in
'You are the FIX session'*)
 n=$(( $(/usr/bin/wc -l < {}) - 1 ))
 [ "$n" = 1 ] || exit 97
 printf '%s' "$last" > {}."$n"
 {action}
 ;;
esac
"#,
        quote(&c.root.join("claude.runs")),
        quote(&c.root.join("claude.fix-prompt"))
    );
    insert(c, "claude", "/bin/mkdir -p 'crates/demo/src'", &fix_branch);
    let sample = if mode == "ci" {
        "shipcraft-pr-ci-failure-made.txt"
    } else {
        "shipcraft-pr-changes-requested.txt"
    };
    let refusal = if mode == "ci" { CI_REFUSAL } else { C };
    fs::write(c.root.join("fix-pr-refusal"), format!("{refusal}\n")).unwrap();
    let ci_write = if mode == "ci" {
        format!(
            r#"/bin/mkdir -p .git/shipcraft/output || exit 97
printf 'test t::a printed SECRET_TOKEN=abc123\n' > .git/shipcraft/output/ci.log
head=$(git rev-parse HEAD) || exit 97
at=$(/bin/date +%s) || exit 97
/usr/bin/sed "s/<HEAD>/$head/g;s/<AT>/$at/g" {} >> .git/shipcraft/runs.jsonl
"#,
            quote(&fixture("runs-ci-row-made.jsonl"))
        )
    } else {
        String::new()
    };
    let second = if mode == "pr-signal" {
        sleep_ready(c, "shipcraft")
    } else if mode == "ci" {
        String::new()
    } else {
        format!(
            "/bin/cat {}\nexit 0\n",
            quote(&fixture("shipcraft-pr-approve.txt"))
        )
    };
    let old = c.root.join("bin/shipcraft");
    let s = fs::read_to_string(&old).unwrap();
    let begin = s.find("pr)\n").unwrap() + 4;
    let end = s[begin..].find("\n;;").unwrap() + begin;
    let body = format!(
        r#"[ "$#" = 5 ] && [ "$2" = --title ] && [ "$4" = --body ] || exit 97
case "$5" in /*) ;; *) exit 97;; esac
case "$5" in {}/*) exit 97;; esac
[ -f "$5" ] || exit 97
/bin/cp "$5" {}
n=$(( $(/usr/bin/grep -x pr {} | /usr/bin/wc -l) ))
case "$n" in
1) git rev-parse HEAD > {} || exit 97 ;;
2) {second} ;;
*) exit 97 ;;
esac
{ci_write}
/usr/bin/sed '$d' {} | /usr/bin/sed '$d' | /usr/bin/sed '$d'
/bin/cat {} >&2
exit 1"#,
        quote(&c.project),
        quote(&c.root.join("pr-body.txt")),
        quote(&c.root.join("shipcraft.calls")),
        quote(&c.root.join("g1")),
        quote(&fixture(sample)),
        quote(&c.root.join("fix-pr-refusal"))
    );
    fs::write(old, format!("{}{}{}", &s[..begin], body, &s[end..])).unwrap();
    gh_fix(c, mode);
}
fn gh_fix(c: &Case, mode: &str) {
    let status = if mode == "ci" {
        "status-ci-failure-made.json"
    } else {
        "status-d3ac435-review-failure.json"
    };
    let views = if mode == "ci" {
        format!(
            "1|2|3) [ \"$3\" = '{BRANCH}' ] || exit 97; /usr/bin/sed \"s/{H}/$head/g\" {} ;;",
            quote(&fixture("pr-view-13-open-made.json"))
        )
    } else {
        format!(
            "1|2) [ \"$3\" = '{BRANCH}' ] || exit 97; /usr/bin/sed \"s/{H}/$head/g\" {} ;;\n3) [ \"$3\" = 13 ] || exit 97; /usr/bin/sed \"s/{H}/$head/g\" {} ;;",
            quote(&fixture("pr-view-13-open-made.json")),
            quote(&fixture("pr-view-13-merged.json"))
        )
    };
    let second_status = if mode == "ci" {
        "status-ci-failure-made.json"
    } else {
        "status-68d2538-success.json"
    };
    c.script(
        "gh",
        &format!(
            r#"{}{}head=$(git rev-parse HEAD) || exit 97
case "$1:$2" in
pr:view)
 [ "$#" = 5 ] && [ "$4" = --json ] || exit 97
 if [ "$5" = comments ]; then
   [ "$3" = 13 ] || exit 97
   printf 'comments\n' >> {}
   /usr/bin/sed "s/{LIVE_HEAD}/$head/g" {}
   exit 0
 fi
 [ "$5" = number,state,headRefOid,mergeCommit,url ] || exit 97
 printf 'view\n' >> {}
 n=$(( $(/usr/bin/wc -l < {}) ))
 case "$n" in
 {views}
 *) exit 97 ;;
 esac ;;
api:*)
 [ "$#" = 2 ] && [ "$2" = "repos/{{owner}}/{{repo}}/commits/$head/status?per_page=100" ] || exit 97
 printf 'status\n' >> {}
 n=$(( $(/usr/bin/wc -l < {}) ))
 case "$n" in
 1) /usr/bin/sed "s/{H}/$head/g;s/{D}/$head/g" {} ;;
 2|3) /usr/bin/sed "s/{H}/$head/g;s/{D}/$head/g" {} ;;
 *) exit 97 ;;
 esac ;;
*) exit 97 ;;
esac
"#,
            behavior::git_guard(c),
            behavior::record(c, "gh"),
            quote(&c.root.join("gh.comments")),
            quote(&fixture("pr-comments-14.json")),
            quote(&c.root.join("gh.views")),
            quote(&c.root.join("gh.views")),
            quote(&c.root.join("gh.statuses")),
            quote(&c.root.join("gh.statuses")),
            quote(&fixture(status)),
            quote(&fixture(second_status))
        ),
    );
}
fn read(c: &Case, name: &str) -> String {
    fs::read_to_string(c.root.join(name)).unwrap()
}
fn heads(c: &Case) -> (String, String) {
    (
        read(c, "g1").trim_end().into(),
        c.git(&["rev-parse", "HEAD"]),
    )
}
fn pr_count(c: &Case) -> usize {
    read(c, "shipcraft.calls")
        .lines()
        .filter(|s| *s == "pr")
        .count()
}
fn prefix_to_round(g: &str, reason: &str) -> Vec<String> {
    let mut p = behavior::base_lines();
    p.extend([
        concat!(me!(), ": shipcraft pr ended: refused").into(),
        format!("{me}: pr #13 {U} at {g}", me = me!()),
    ]);
    if reason == "review" {
        p.push(format!(
            "{me}: ci passed at {g}: on this machine: CI passed",
            me = me!()
        ));
    }
    p.push(concat!(me!(), ": shipcraft pr refused:").into());
    p.extend(
        if reason == "ci" { CI_REFUSAL } else { C }
            .lines()
            .map(|s| format!("{me}: > {s}", me = me!())),
    );
    p.push(format!(
        "{me}: {} at {g}: {} (round 1 of 2)",
        if reason == "ci" {
            "ci failed"
        } else {
            "review requested changes"
        },
        if reason == "ci" { CI_DESC } else { REVIEW_DESC },
        me = me!()
    ));
    p
}
fn review_success(g: &str, f: &str) -> Vec<String> {
    let mut p = prefix_to_round(g, "review");
    p.extend([
        format!(
            "{me}: fix started: claude (review round 1 of 2) at {g}",
            me = me!()
        ),
        concat!(me!(), ": fix ended: exit 0").into(),
        format!("{me}: fix committed at {f}", me = me!()),
        format!(
            "{me}: shipcraft pr started: feat: item 002, {TITLE}",
            me = me!()
        ),
        concat!(me!(), ": shipcraft pr ended: exit 0").into(),
        format!("{me}: pr #13 {U} at {f}", me = me!()),
        format!(
            "{me}: ci passed at {f}: on this machine: CI passed",
            me = me!()
        ),
        format!(
            "{me}: review approved at {f}: on this machine: APPROVE, Blocking 0 (codex)",
            me = me!()
        ),
        behavior::waiting(),
        format!("{me}: merged {M}", me = me!()),
        concat!(me!(), ": done: item 002").into(),
    ]);
    p
}
fn fix_start_json(at: &Value, reason: &str, g: &str) -> Value {
    json!({"v":1,"kind":"start","item":"002","phase":"fix","attempt":1,"agent":"claude","model":null,"effort":null,"at":at,"pack":"none","red_commit":null,"lock":LOCK,"reason":reason,"head":g})
}
fn fix_end_json(at: &Value, result: &str, f: Option<&str>, interrupted: bool) -> Value {
    let mut v = json!({"v":1,"kind":"end","item":"002","phase":"fix","attempt":1,"at":at,"result":result,"exit":if interrupted { None } else { Some(0) },"timed_out":false,"session":if interrupted { None } else { Some("00000000-0000-0000-0000-000000000000") },"tokens":if interrupted { json!({"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0}) } else { json!({"input":10,"cache_read":309274,"cache_write":62569,"output":1010,"reasoning":59}) },"cost_usd":if interrupted { None } else { Some(0.5826468) },"red_commit":null,"lock":null});
    if let Some(f) = f {
        v["fix_commit"] = json!(f);
    }
    v
}
fn ci_cap(f: &str) -> String {
    format!(
        "{me} refused: item 002 reached its CI round cap on PR #13 (2 failures in a row)\nWhy: shipcraft/ci is failure at {f}: {CI_DESC}; {me} starts no fix session past the cap, and the item waits for a person\nNext: read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir) and fix the failure on {BRANCH} as AGENTS.md says, then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13\n",
        me = me!()
    )
}

fn notify_script(c: &Case) -> std::path::PathBuf {
    let p = c.root.join("notify.sh");
    fs::write(&p,format!(r#"#!/bin/sh
n=$(/bin/cat | /usr/bin/wc -c | /usr/bin/tr -d ' ')
printf '%s %s %s %s %s stdin:%s token:%s pat:%s sc:%s\n' "$1" "$2" "$3" "$4" "$5" "$n" "${{GH_TOKEN:-none}}" "${{GITHUB_PAT_020:-none}}" "${{SHIPCRAFT_X_020:-none}}" >> {}
printf 'NOISE\n'
printf 'NOISE\n' >&2
"#,quote(&c.root.join("notify.log")))).unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
    p
}

#[test] // Criterion 19(a,b): flags are not durable run settings.
fn ci_cap_one_notifies_then_a_plain_rerun_spends_the_default_fix_round() {
    let c = Case::new("ci-cap-one-rerun");
    prepare_fix(&c, "ci");
    let s = notify_script(&c);
    let mut cmd = behavior::command(&c);
    cmd.args(["--ci-cap=1", &format!("--notify={}", s.display())]);
    let out = run_child(&c, cmd, "first");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let (g, _) = heads(&c);
    let mut want = prefix_to_round(&g, "ci");
    let last = want.last_mut().unwrap();
    *last = last.replace("(round 1 of 2)", "(round 1 of 1)");
    want.push(concat!(me!(), ": notified: ci-cap").into());
    assert_eq!(text(&out.stdout), behavior::lines(&want));
    assert_eq!(
        text(&out.stderr),
        ci_cap(&g).replace("2 failures in a row", "1 failure in a row")
    );
    assert_eq!(read(&c, "claude.runs"), "run\n");
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows.iter()
            .map(|r| (r["phase"].as_str().unwrap(), r["kind"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        [
            ("red", "start"),
            ("red", "end"),
            ("green", "start"),
            ("green", "end")
        ]
    );
    let notice = format!("ci-cap 002 13 {U} {g} stdin:0 token:none pat:none sc:none\n");
    assert_eq!(read(&c, "notify.log"), notice);
    let out = run_child(&c, behavior::command(&c), "again");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let (_, f) = heads(&c);
    let mut want = vec![
        format!("{me}: item 002: {TITLE}", me = me!()),
        format!("{me}: resuming item 002 at pr on {BRANCH}", me = me!()),
        format!("{me}: pr #13 {U} at {g}", me = me!()),
        format!(
            "{me}: ci failed at {g}: {CI_DESC} (round 1 of 2)",
            me = me!()
        ),
        format!(
            "{me}: fix started: claude (ci round 1 of 2) at {g}",
            me = me!()
        ),
        concat!(me!(), ": fix ended: exit 0").into(),
        format!("{me}: fix committed at {f}", me = me!()),
        format!(
            "{me}: shipcraft pr started: feat: item 002, {TITLE}",
            me = me!()
        ),
        concat!(me!(), ": shipcraft pr ended: refused").into(),
        format!("{me}: pr #13 {U} at {f}", me = me!()),
        concat!(me!(), ": shipcraft pr refused:").into(),
    ];
    want.extend(
        CI_REFUSAL
            .lines()
            .map(|s| format!("{me}: > {s}", me = me!())),
    );
    want.push(format!(
        "{me}: ci failed at {f}: {CI_DESC} (round 2 of 2)",
        me = me!()
    ));
    assert_eq!(text(&out.stdout), behavior::lines(&want));
    assert_eq!(text(&out.stderr), ci_cap(&f));
    assert_eq!(read(&c, "claude.runs"), "run\nrun\n");
    let next = read_rows(&c);
    assert_eq!(next.len(), 6);
    assert_eq!(&next[..4], &rows);
    assert_eq!(next[4], fix_start_json(&next[4]["at"], "ci", &g));
    assert_eq!(next[5], fix_end_json(&next[5]["at"], "ok", Some(&f), false));
    assert_eq!(read(&c, "gh.views"), "view\nview\nview\n");
    assert_eq!(read(&c, "notify.log"), notice);
}
#[test] // Criterion 19(c).
fn review_cap_one_stops_before_comment_or_fix() {
    let c = Case::new("review-cap-one");
    prepare_fix(&c, "review");
    let mut cmd = behavior::command(&c);
    cmd.arg("--review-cap=1");
    let out = run_child(&c, cmd, "first");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let (g, _) = heads(&c);
    let mut want = prefix_to_round(&g, "review");
    let last = want.last_mut().unwrap();
    *last = last.replace("(round 1 of 2)", "(round 1 of 1)");
    assert_eq!(text(&out.stdout), behavior::lines(&want));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: item 002 reached its review round cap on PR #13 (1 review with Blocking findings)\nWhy: shipcraft/review is failure at {g}: {REVIEW_DESC}; {me} starts no fix session past the cap, and the item waits for a person\nNext: read the review on {U} and start a review round on {BRANCH} as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13\n",
            me = me!()
        )
    );
    assert_eq!(read(&c, "claude.runs"), "run\n");
    assert!(!c.root.join("gh.comments").exists());
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|r| r["phase"] != "fix"));
}
