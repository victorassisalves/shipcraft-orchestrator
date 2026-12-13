include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::path::Path;
use std::process::Command;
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

#[test] // AC 24
fn run_pr_resolves_relative_tmpdir_and_refuses_ignored_project_tmpdir() {
    for subcase in ["relative", "inside-project"] {
        let c = Case::new(&format!("pr-tmpdir-{subcase}"));
        prepare(&c, "approved");
        let inside = c.project.join("ignored/tmp");
        if subcase == "inside-project" {
            fs::create_dir_all(&inside).unwrap();
        }
        // Keep clean_command's environment isolation; this criterion explicitly
        // starts orq at the case root, a different directory from its project.
        let mut cmd = command(&c);
        cmd.current_dir(&c.root).env(
            "TMPDIR",
            if subcase == "relative" {
                Path::new("tmp")
            } else {
                &inside
            },
        );
        let out = cmd.output().unwrap();
        if subcase == "relative" {
            assert_eq!(out.status.code(), Some(0), "{subcase}: {out:?}");
            assert!(out.stderr.is_empty(), "{subcase}: {out:?}");
            let mut p = approved(&c);
            p.extend([
                format!("{me}: merged {M}", me = me!()),
                concat!(me!(), ": done: item 002").into(),
            ]);
            assert_eq!(text(&out.stdout), lines(&p), "{subcase}: stdout");
            let g = c.git(&["rev-parse", "HEAD"]);
            assert_eq!(
                read(&c, "gh.calls"),
                format!(
                    "pr\nview\n{BRANCH}\n--json\nnumber,state,headRefOid,mergeCommit,url\napi\nrepos/{{owner}}/{{repo}}/commits/{g}/status?per_page=100\npr\nview\n13\n--json\nnumber,state,headRefOid,mergeCommit,url\n"
                ),
                "{subcase}: gh calls"
            );
            let calls = read(&c, "shipcraft.calls");
            let v: Vec<_> = calls.lines().collect();
            assert_eq!(v.len(), 9, "{subcase}: shipcraft call count");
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
                ],
                "{subcase}: shipcraft calls"
            );
            let body = Path::new(v[8]);
            assert!(body.is_absolute(), "{subcase}: absolute body path");
            assert!(
                body.starts_with(c.root.join("tmp").canonicalize().unwrap()),
                "{subcase}: canonical temp base"
            );
            assert!(!body.exists(), "{subcase}: body removed");
            assert_eq!(
                read(&c, "pr-body.txt"),
                format!(
                    "Item 002: {TITLE}\n\nItem file: {ITEM}\nOpened by {me} run on {BRANCH}. {me} never merges; the owner does (ADR-009).\n",
                    me = me!()
                ),
                "{subcase}: body bytes"
            );
            assert_eq!(
                c.git(&["branch", "--show-current"]),
                BRANCH,
                "{subcase}: branch"
            );
            assert_eq!(
                c.git(&["rev-list", "--count", "main..HEAD"]),
                "3",
                "{subcase}: commits"
            );
            assert!(
                c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
                    .is_empty(),
                "{subcase}: clean tree"
            );
            assert!(
                fs::read_dir(c.root.join("tmp")).unwrap().next().is_none(),
                "{subcase}: temp base empty"
            );
            for name in ["gh.calls", "shipcraft.calls"] {
                for arg in read(&c, name).lines() {
                    assert!(
                        ![
                            "merge", "create", "edit", "close", "--merge", "-X", "--method"
                        ]
                        .contains(&arg),
                        "{subcase}: {name}: {arg}"
                    );
                }
            }
        } else {
            assert_eq!(out.status.code(), Some(1), "{subcase}: {out:?}");
            let project = c.project.canonicalize().unwrap();
            assert_eq!(
                text(&out.stderr),
                format!(
                    "{me} refused: shipcraft pr failed\nWhy: the temporary folder {}/ignored/tmp is inside the project {}; set TMPDIR to a folder outside it\nNext: check gh pr view {BRANCH} (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on {BRANCH} again and merge the PR yourself\n",
                    project.display(),
                    project.display(),
                    me = me!()
                ),
                "{subcase}: refusal"
            );
            assert_eq!(text(&out.stdout), lines(&base_lines()), "{subcase}: stdout");
            assert!(
                !read(&c, "shipcraft.calls").lines().any(|line| line == "pr"),
                "{subcase}: shipcraft pr never ran"
            );
            assert!(!c.root.join("gh.calls").exists(), "{subcase}: gh never ran");
            assert!(
                fs::read_dir(&inside).unwrap().all(|entry| !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("orq-pr-body-")),
                "{subcase}: no PR body folder"
            );
        }
    }
}
