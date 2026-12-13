#![allow(dead_code)] // Setup copied from run_pr.rs.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output, Stdio};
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
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GH_")
            || name.to_string_lossy().starts_with("GITHUB_")
            || name.to_string_lossy().starts_with("SHIPCRAFT_")
        {
            cmd.env_remove(name);
        }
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

// Scripts here are notification recorders only; they never show a notification.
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
const USAGE: &str = concat!(
    me!(),
    ": usage: ",
    me!(),
    " run <project> <item> [--dry-run] | ",
    me!(),
    " --version\n"
);
const NOTIFY_NEXT: &str = "Next: give --notify the absolute path of an executable file outside the project and its .orq folder, or leave --notify out\n";
#[test] // Criterion 15: controls.
fn bad_flag_values_and_duplicates_remain_usage_errors_before_any_write() {
    let c = Case::new("limits-invalid-flags");
    prepare(&c, "approved");
    for args in [
        vec!["--ci-cap=0"],
        vec!["--ci-cap=6"],
        vec!["--ci-cap=x"],
        vec!["--ci-cap=+3"],
        vec!["--ci-cap=12"],
        vec!["--ci-cap="],
        vec!["--ci-cap"],
        vec!["--review-cap=0"],
        vec!["--merge-wait=10081"],
        vec!["--merge-wait=-1"],
        vec!["--merge-wait=123456"],
        vec!["--notify="],
        vec!["--notify=bin/notify"],
        vec!["--ci-cap=2", "--ci-cap=3"],
        vec!["--merge-wait=5", "--merge-wait=5"],
    ] {
        let out = command(&c).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(text(&out.stderr), USAGE);
        assert!(!c.project.join(".git/orq").exists());
    }
}
#[test] // Criterion 15: maximums, leading zeros, '=' in path and ignored nonexistent program.
fn valid_limits_are_checked_then_ignored_by_dry_run() {
    let c = Case::new("limits-dry-run");
    prepare(&c, "approved");
    let base = command(&c).arg("--dry-run").output().unwrap();
    assert_eq!(base.status.code(), Some(0));
    for args in [
        vec![
            "--dry-run",
            "--ci-cap=5",
            "--review-cap=1",
            "--merge-wait=10080",
            "--notify=/nonexistent/a=b",
        ],
        vec!["--merge-wait=060", "--dry-run"],
    ] {
        let out = command(&c).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(out.stdout, base.stdout);
        assert!(out.stderr.is_empty());
        assert!(!c.project.join(".git/orq").exists());
    }
}
fn before_ports(c: &Case, out: &Output, want: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(text(&out.stderr), want);
    assert!(!c.project.join(".git/orq").exists());
    for file in ["codex.calls", "claude.calls", "shipcraft.calls", "gh.calls"] {
        assert!(!c.root.join(file).exists(), "{file}");
    }
}
#[test] // Criterion 16(a).
fn non_executable_notify_program_refuses_before_ports_or_journal() {
    let c = Case::new("notify-plain");
    prepare(&c, "approved");
    let p = c.root.join("plain");
    fs::write(&p, "exit 0\n").unwrap();
    let out = command(&c)
        .arg(format!("--notify={}", p.display()))
        .output()
        .unwrap();
    before_ports(
        &c,
        &out,
        &format!(
            "{me} refused: --notify names no program {me} can run\nWhy: {} is not an executable regular file\n{NOTIFY_NEXT}",
            p.display(),
            me = me!()
        ),
    );
}
#[test] // Criterion 16(b,c).
fn program_inside_project_or_sibling_orq_folder_refuses_before_ports() {
    for sibling in [false, true] {
        let c = Case::new(if sibling {
            "notify-in-orq"
        } else {
            "notify-in-project"
        });
        prepare(&c, "approved");
        let folder = if sibling {
            c.root.join("project with spaces.orq")
        } else {
            c.project.clone()
        };
        fs::create_dir_all(&folder).unwrap();
        let p = folder.join("notify.sh");
        fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        let out = command(&c)
            .arg(format!("--notify={}", p.display()))
            .output()
            .unwrap();
        before_ports(
            &c,
            &out,
            &format!(
                "{me} refused: --notify names a program inside {}\nWhy: {} is inside {}, which the agent sessions of {me} run can write; {me} would run what a session wrote, with {me}'s rights\n{NOTIFY_NEXT}",
                folder.display(),
                p.display(),
                folder.display(),
                me = me!()
            ),
        );
    }
}
#[test] // Criterion 17.
fn zero_wait_notifies_without_stdin_secrets_noise_or_merge() {
    let c = Case::new("notify-zero-wait");
    prepare(&c, "wait-signal");
    let s = notify_script(&c);
    fs::write(c.root.join("stdin.txt"), "abc\n").unwrap();
    let start = Instant::now();
    let out = command(&c)
        .args(["--merge-wait=0", &format!("--notify={}", s.display())])
        .stdin(Stdio::from(
            fs::File::open(c.root.join("stdin.txt")).unwrap(),
        ))
        .env("GH_TOKEN", "t0ken-020")
        .env("GITHUB_PAT_020", "p4t-020")
        .env("SHIPCRAFT_X_020", "s-020")
        .output()
        .unwrap();
    assert!(start.elapsed() < Duration::from_secs(25));
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let mut want = approved(&c);
    want.extend([
        concat!(me!(), ": notified: merge-wait").into(),
        concat!(me!(), ": notified: merge-timeout").into(),
    ]);
    assert_eq!(text(&out.stdout), lines(&want));
    let g = c.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: PR #13 was not merged within 0 min\nWhy: {me} read PR #13 open at {g} for 0 min or more, with no merge, no close and no new head (the limit --merge-wait gave); {me} never merges\nNext: PR #13 stays open at {U}; merge it yourself with shipcraft merge 13 once you checked it, then run {me} run again: it reads the merge and ends the item; to wait longer before the merge, run the same command with a larger --merge-wait or without it, keeping its --ci-cap and --review-cap\n",
            me = me!()
        )
    );
    assert_eq!(
        read(&c, "notify.log"),
        format!(
            "merge-wait 002 13 {U} {g} stdin:0 token:none pat:none sc:none\nmerge-timeout 002 13 {U} {g} stdin:0 token:none pat:none sc:none\n"
        )
    );
    assert_eq!(read(&c, "gh.views"), "view\nview\n");
    no_writes(&c);
    tmp_empty(&c);
}
