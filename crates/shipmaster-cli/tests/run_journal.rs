include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_core::Timestamp;
use std::fs::{self, OpenOptions, TryLockError};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use support::*;

#[allow(dead_code)]
mod mechanical {
    use super::{run_child, support::*};
    use std::fs;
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
    pub(super) const TITLE: &str = "Fix a word in the README (0.1 Pilot)";
    pub(super) const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
    pub(super) const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
    pub(super) const H: &str = "68d2538787714139583150e290eeaac5d4742506";
    pub(super) const D: &str = "d3ac435cd63faaaccdb3a882b31492ddcb140be8";
    pub(super) fn pr_script(c: &Case) -> String {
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
    pub(super) fn gh_fake(c: &Case) {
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
    pub(super) fn lines(p: &[String]) -> String {
        format!("{}\n", p.join("\n"))
    }
    pub(super) fn read(c: &Case, name: &str) -> String {
        fs::read_to_string(c.root.join(name)).unwrap()
    }
    pub(super) fn tmp_empty(c: &Case) {
        assert!(fs::read_dir(c.root.join("tmp")).unwrap().next().is_none());
    }
    pub(super) fn prepare(c: &Case, mode: &str) {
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
            c.script(
                name,
                &format!("{}{}{}", git_guard(c), agent_record(c, name), body),
            );
        }
        fs::create_dir(c.root.join("tmp")).unwrap();
        gh_fake(c);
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
    pub(super) fn expected(c: &Case, files: bool) -> Vec<String> {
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
    pub(super) fn recovery() -> String {
        format!(
            "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH} to start over (this drops any commit on {BRANCH}), or finish the item by hand on {BRANCH}"
        )
    }
    pub(super) fn lane_next() -> String {
        format!(
            "Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D {BRANCH}, move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on main) and run {me} run again",
            me = me!()
        )
    }
    pub(super) fn success(c: &Case, files: bool) {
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
}

#[allow(dead_code)]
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
    fn ready(&mut self) -> u32 {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            self.running("claude ready");
            if let Some(pid) = pid_at(&self.c.root.join("claude.ready")) {
                self.agents.push(pid);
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
        if matches!(self.name, "first" | "run")
            && let Some(pid) = pid_at(&self.c.root.join("claude.ready"))
            && !self.retired.contains(&pid)
            && !self.agents.contains(&pid)
        {
            self.agents.push(pid);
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
fn empty_lock(c: &Case) {
    assert_eq!(fs::read(c.project.join(".git/orq/run.lock")).unwrap(), b"");
}
#[test] // AC 18
fn mechanical_binary_records_exact_two_rows_and_releases_lock_without_new_stdout() {
    let c = Case::new("journal-mechanical");
    mechanical::prepare(&c, "committed");
    let out = mechanical::invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    assert_eq!(
        text(&out.stdout),
        mechanical::lines(&mechanical::expected(&c, false))
    );
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2]["kind"], "merged");
    assert_eq!(rows[2]["item"], "901");
    assert_eq!(rows[0], start_row("901", "green", &rows[0]["at"]));
    assert_eq!(rows[1], end_row("901", "green", &rows[1]["at"], false));
    empty_lock(&c);
    mechanical::tmp_empty(&c);
    assert!(c.git(&["status", "--porcelain"]).is_empty());
}
#[test] // AC 19
fn behavior_binary_records_red_commit_and_lock_again_before_green() {
    let c = Case::new("journal-behavior");
    behavior::prepare(&c, "approved");
    let out = behavior::invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let mut p = behavior::approved(&c);
    p.extend([
        format!("{me}: merged {}", behavior::M, me = me!()),
        concat!(me!(), ": done: item 002").into(),
    ]);
    assert_eq!(text(&out.stdout), behavior::lines(&p));
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[4]["kind"], "merged");
    assert_eq!(rows[4]["item"], "002");
    let red = c.git(&["rev-parse", "HEAD~2"]);
    assert_eq!(
        c.git(&["log", "-1", "--format=%s", "HEAD~2"]),
        "test: RED for item 002"
    );
    let mut re = end_row("002", "red", &rows[1]["at"], false);
    re["red_commit"] = json!(red);
    re["lock"] = json!(behavior::LOCK);
    let mut gs = start_row("002", "green", &rows[2]["at"]);
    gs["red_commit"] = json!(red);
    gs["lock"] = json!(behavior::LOCK);
    assert_eq!(
        rows[..4],
        [
            start_row("002", "red", &rows[0]["at"]),
            re,
            gs,
            end_row("002", "green", &rows[3]["at"], false)
        ]
    );
    empty_lock(&c);
}
#[test] // AC 20
fn second_run_names_holder_dry_run_bypasses_lock_and_sigint_ends_attempt() {
    let c = Case::new("journal-contention");
    mechanical::prepare(&c, "interrupt");
    let mut first = Guard::start(&c, mechanical::command(&c), "first");
    let pid = first.ready();
    let holder_pid = first.child.id();
    let out = run_child(&c, mechanical::command(&c), "second");
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    let stderr = text(&out.stderr);
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines.len(), 3);
    let prefix = format!(
        "{me} refused: another {me} run holds this checkout (pid {holder_pid}, item 901, since ",
        me = me!()
    );
    let since = lines[0]
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(')'))
        .expect("first holder pid, item, since");
    assert!(Timestamp::parse(since).is_some());
    let k = c.project.join(".git/orq/run.lock");
    assert_eq!(
        lines[1],
        format!(
            "Why: one {me} run per checkout or worktree; it holds the run lock {}",
            k.display(),
            me = me!()
        )
    );
    assert_eq!(
        lines[2],
        format!(
            "Next: wait for that run to end, or stop it with kill -INT {holder_pid} (it stops its session and records the attempt as interrupted), then run {me} run again; if it refuses because the item's branch exists, follow its Next line",
            me = me!()
        )
    );
    let mut dry = mechanical::command(&c);
    dry.arg("--dry-run");
    let out = run_child(&c, dry, "dry");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty());
    let lines: Vec<_> = text(&out.stdout).lines().collect();
    assert_eq!(
        lines.first().copied(),
        Some(concat!(
            me!(),
            ": item 901: Fix a word in the README (0.1 Pilot)"
        ))
    );
    assert_eq!(
        lines.last().copied(),
        Some(concat!(me!(), ": dry run: no session started"))
    );
    assert_eq!(mechanical::read(&c, "claude.runs"), "run\n");
    first.signal("INT");
    let out = first.finish();
    assert_eq!(out.status.code(), Some(130));
    assert_eq!(
        text(&out.stdout),
        mechanical::lines(&mechanical::prefix()[..4])
    );
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: {me} run was interrupted\nWhy: {me} got SIGINT during the green session (claude) and stopped that session's process group\n{}\n",
            mechanical::recovery(),
            me = me!()
        )
    );
    first.gone(pid);
    assert_eq!(
        mechanical::read(&c, "shipcraft.calls"),
        "status\nstatus\nstatus\n"
    );
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows,
        [
            start_row("901", "green", &rows[0]["at"]),
            end_row("901", "green", &rows[1]["at"], true)
        ]
    );
}
#[test] // AC 21
fn sigkill_releases_kernel_lock_without_end_row_while_session_is_alive() {
    let c = Case::new("journal-killed");
    mechanical::prepare(&c, "interrupt");
    let mut first = Guard::start(&c, mechanical::command(&c), "first");
    let pid = first.ready();
    let k = c.project.join(".git/orq/run.lock");
    let file = OpenOptions::new().read(true).write(true).open(&k).unwrap();
    assert!(matches!(file.try_lock(), Err(TryLockError::WouldBlock)));
    drop(file);
    first.signal("KILL");
    let out = first.finish();
    assert_eq!(out.status.signal(), Some(9));
    assert!(kill(&c, &["-0", &pid.to_string()]));
    let file = OpenOptions::new().read(true).write(true).open(&k).unwrap();
    file.try_lock().expect(concat!(
        "kernel releases dead ",
        me!(),
        " lock; session must not inherit it"
    ));
    assert!(!fs::read(&k).unwrap().is_empty());
    let rows = read_rows(&c);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0], start_row("901", "green", &rows[0]["at"]));
    assert!(kill(&c, &["-s", "KILL", "--", &format!("-{pid}")]));
    first.gone(pid);
}
#[test] // AC 22
fn unwritable_journal_refuses_before_branch_or_session_and_releases_lock() {
    let c = Case::new("journal-unwritable");
    mechanical::prepare(&c, "committed");
    let j = c.project.join(".git/orq/journal.jsonl");
    fs::create_dir_all(&j).unwrap();
    let out = mechanical::invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty());
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: the attempt journal cannot be opened\nWhy: cannot open {}: Is a directory (os error 21)\nNext: fix what the Why line says ({me} keeps its attempt journal in the repository's git common dir), then run {me} run again\n",
            j.display(),
            me = me!()
        )
    );
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert!(c.git(&["branch", "--list", mechanical::BRANCH]).is_empty());
    for name in ["claude.runs", "codex.runs"] {
        assert!(!c.root.join(name).exists(), "{name}");
    }
    assert_eq!(mechanical::read(&c, "shipcraft.calls"), "status\n");
    empty_lock(&c);
}
