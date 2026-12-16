#![allow(dead_code)] // Reuse the existing GitHub CI harness without changing its locked file.
include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Output;
use support::*;
const H: &str = "68d2538787714139583150e290eeaac5d4742506";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const M: &str = "042d9f72856b2055767864d16ee947dea750d7c3";
const BRANCH: &str = "item/901-readme-word";
const TITLE: &str = "Fix a word in the README (0.1 Pilot)";
const RECHECK: &str = "ci = \"github\"\nsuite_checks = [\"suite\"]";
const RECHECK_DESC: &str = "GitHub Actions (re-check)";
const CHECK_URL: &str = "https://github.com/o/r/actions/runs/4242/job/301";
const LOG: &str = "test\tRun tests\t2026-12-12T04:19:00Z failures: t::a\ntest\tRun tests\t2026-12-12T04:19:01Z SECRET_TOKEN=***\n";
const SUITE_REFUSAL: &str = "shipcraft refused: PR #13 is not ready: GitHub check suite failed; review did not run\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again\n";
const TIMEOUT_REFUSAL: &str = "shipcraft refused: PR #13 is not ready: CI was not green within 1800 s (suite pending); review did not run\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again\n";
const RECHECK_REFUSAL: &str = "shipcraft refused: PR #13 is not ready: GitHub shipcraft/ci returned failure; review did not run\nWhy: merging requires green CI and review on the latest PR commit\nNext: fix what the layer reported, commit and run shipcraft pr again\n";
fn read(c: &Case, name: &str) -> String {
    fs::read_to_string(c.root.join(name)).unwrap()
}
fn put(c: &Case, name: &str, text: &str) {
    fs::write(c.root.join(name), text).unwrap();
}
fn prepare(c: &Case, base: &str, tree: Option<&str>) {
    c.init();
    let config = include_str!("fixtures/shipcraft.toml");
    c.write(".shipcraft.toml", &config.replace("ci = \"local\"", base));
    c.write(
        "docs/items/item-901-readme-word.md",
        include_str!("fixtures/item-901-readme-word.md"),
    );
    c.write("README.md", "teh word\n");
    c.write(".gitignore", "ignored/\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    c.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    if let Some(tree) = tree {
        c.write(".shipcraft.toml", &config.replace("ci = \"local\"", tree));
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "working tree config"]);
    }
    fs::create_dir(c.root.join("tmp")).unwrap();
    c.script("codex", "exit 97");
    c.script(
        "shipcraft",
        &format!(
            r#"printf '%s\n' "$@" >> {calls}
case "$1" in
status) /bin/cat {status} ;;
pr)
 printf 'pr\n' >> {prs}
 n=$(( $(/usr/bin/wc -l < {prs}) ))
 /bin/cat {root}/pr.out.$n
 /bin/cat {root}/pr.err.$n >&2
 exit "$(/bin/cat {root}/pr.code.$n)" ;;
*) exit 97 ;;
esac"#,
            calls = quote(&c.root.join("shipcraft.calls")),
            status = quote(&fixture("status.txt")),
            prs = quote(&c.root.join("shipcraft.prs")),
            root = quote(&c.root)
        ),
    );
    c.script("claude", &format!(r#"printf 'run\n' >> {runs}
case "$*" in
*'You are the FIX session'*)
 printf 'fix\n' >> {fixes}
 n=$(( $(/usr/bin/wc -l < {fixes}) ))
 for arg do case "$arg" in 'You are the FIX session'*) printf '%s' "$arg" > {root}/claude.fix-prompt.$n ;; esac; done
 printf 'fixed\n' >> README.md
 git add README.md && git commit -q -m "fix: by the fake claude $n" || exit 97 ;;
*'You are the MECHANICAL session.'*)
 printf 'the word\n' > README.md
 git add README.md && git commit -q -m 'docs: fix a word in the README' || exit 97
 git rev-parse HEAD > {root}/g1 ;;
*) exit 97 ;;
esac
/bin/cat {result}"#,
        runs=quote(&c.root.join("claude.runs")), fixes=quote(&c.root.join("claude.fixes")),
        root=quote(&c.root), result=quote(&fixture("claude-green-result.json"))));
    c.script("gh", &format!(r#"printf '%s\n' "$@" >> {calls}
head=$(git rev-parse HEAD) || exit 97
case "$1:$2" in
pr:view)
 [ "$#" = 5 ] && [ "$4" = --json ] && [ "$5" = number,state,headRefOid,mergeCommit,url ] || exit 97
 printf 'view\n' >> {views}
 n=$(( $(/usr/bin/wc -l < {views}) ))
 /usr/bin/sed "s/{H}/$head/g" {root}/view.json.$n ;;
api:*)
 [ "$#" = 2 ] || exit 97
 case "$2" in
 "repos/{{owner}}/{{repo}}/commits/$head/status?per_page=100") kind=status ;;
 "repos/{{owner}}/{{repo}}/commits/$head/check-runs?check_name=suite&filter=latest&per_page=100") kind=checks ;;
 "repos/{{owner}}/{{repo}}/actions/runs/4242") kind=action ;;
 "repos/{{owner}}/{{repo}}/actions/runs/4242/attempts/3/jobs?per_page=100") kind=jobs ;;
 *) exit 97 ;;
 esac
 printf '%s\n' "$kind" >> {root}/gh.$kind
 n=$(( $(/usr/bin/wc -l < {root}/gh.$kind) ))
 /usr/bin/sed "s/{H}/$head/g" {root}/$kind.json.$n ;;
run:view)
 [ "$#" = 4 ] && [ "$3" = 4242 ] && [ "$4" = --log-failed ] || exit 97
 /bin/cat {root}/runlog.out
 /bin/cat {root}/runlog.err >&2
 exit "$(/bin/cat {root}/runlog.code)" ;;
*) exit 97 ;;
esac"#,
        root=quote(&c.root), calls=quote(&c.root.join("gh.calls")), views=quote(&c.root.join("gh.views"))));
    for n in 1..=3 {
        put(
            c,
            &format!("view.json.{n}"),
            if n == 3 {
                include_str!("fixtures/pr-view-13-merged.json")
            } else {
                include_str!("fixtures/pr-view-13-open-made.json")
            },
        );
    }
    put(c, "runlog.out", LOG);
    put(c, "runlog.err", "");
    put(c, "runlog.code", "0");
}
fn pr(c: &Case, n: usize, refusal: Option<&str>) {
    put(
        c,
        &format!("pr.out.{n}"),
        "shipcraft: waiting for GitHub shipcraft/ci and suite at 68d2538 (up to 1800 s)\n",
    );
    put(c, &format!("pr.err.{n}"), refusal.unwrap_or(""));
    put(
        c,
        &format!("pr.code.{n}"),
        if refusal.is_some() { "1" } else { "0" },
    );
}
fn statuses(c: &Case, n: usize, ci: Option<&str>, review: bool, description: &str) {
    let mut value: Value =
        serde_json::from_str(include_str!("fixtures/status-68d2538-success.json")).unwrap();
    let original = value["statuses"].as_array().unwrap().clone();
    let mut rows = vec![];
    if let Some(ci) = ci {
        let mut row = original[0].clone();
        row["state"] = json!(ci);
        row["description"] = json!(description);
        rows.push(row);
    }
    if review {
        rows.push(original[1].clone());
    }
    value["total_count"] = json!(rows.len());
    value["statuses"] = json!(rows);
    put(c, &format!("status.json.{n}"), &value.to_string());
}
fn checks(c: &Case, n: usize, states: &[(&str, Option<&str>)], url: &str) {
    let rows: Vec<Value> = states.iter().map(|(state, conclusion)| json!({
        "id":301,"name":"suite","status":state,"conclusion":conclusion,"details_url":url,"html_url":url
    })).collect();
    put(
        c,
        &format!("checks.json.{n}"),
        &json!({"total_count":rows.len(),"check_runs":rows}).to_string(),
    );
}
fn invoke(c: &Case) -> Output {
    let mut command = c.clean_command(
        Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
        &c.project,
    );
    command
        .env(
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
        command.env_remove(name);
    }
    command.output().unwrap()
}
fn rows(c: &Case) -> Vec<Value> {
    fs::read_to_string(c.project.join(".git/orq/journal.jsonl"))
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn no_fix(c: &Case) {
    assert_eq!(read(c, "claude.runs"), "run\n");
    assert!(!rows(c).iter().any(|row| row["phase"] == "fix"));
}
fn no_log_call(c: &Case) {
    assert!(!read(c, "gh.calls").contains("--log-failed"));
}
fn lines(rows: &[String]) -> String {
    format!("{}\n", rows.join("\n"))
}
fn prefix(head: &str, refused: bool) -> Vec<String> {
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
        concat!(me!(), ": green committed: mechanical change, no lock").into(),
        format!(
            "{me}: shipcraft pr started: chore: item 901, {TITLE}",
            me = me!()
        ),
        format!(
            "{me}: shipcraft pr ended: {}",
            if refused { "refused" } else { "exit 0" },
            me = me!()
        ),
        format!("{me}: pr #13 {U} at {head}", me = me!()),
    ]
}
fn quoted(p: &mut Vec<String>, refusal: &str) {
    p.push(concat!(me!(), ": shipcraft pr refused:").into());
    p.extend(
        refusal
            .lines()
            .map(|line| format!("{me}: > {line}", me = me!())),
    );
}
fn round(p: &mut Vec<String>, head: &str, n: usize) {
    p.push(format!(
        "{me}: ci failed at {head}: GitHub check suite failed (round {n} of 2)",
        me = me!()
    ));
}
fn after_fix(p: &mut Vec<String>, head: &str, fixed: &str, refused: bool) {
    p.extend([
        format!(
            "{me}: fix started: claude (ci round 1 of 2) at {head}",
            me = me!()
        ),
        concat!(me!(), ": fix ended: exit 0").into(),
        format!("{me}: fix committed at {fixed}", me = me!()),
        format!(
            "{me}: shipcraft pr started: chore: item 901, {TITLE}",
            me = me!()
        ),
        format!(
            "{me}: shipcraft pr ended: {}",
            if refused { "refused" } else { "exit 0" },
            me = me!()
        ),
        format!("{me}: pr #13 {U} at {fixed}", me = me!()),
    ]);
}
fn finish(p: &mut Vec<String>, head: &str, ci: &str) {
    p.extend([
        format!("{me}: ci passed at {head}: {ci}", me = me!()),
        format!("{me}: review approved at {head}: on this machine: APPROVE, Blocking 0 (codex)", me = me!()),
        format!("{me}: waiting for your merge of PR #13 (shipcraft merge 13, or the button on {U}); {me} never merges", me = me!()),
        format!("{me}: merged {M}", me = me!()), concat!(me!(), ": done: item 901").into(),
    ]);
}
fn log_next() -> String {
    format!(
        "Next: read the failed check on {U}, fix it on {BRANCH} as AGENTS.md says, then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13\n"
    )
}
fn failed_first(c: &Case, ci: Option<&str>) {
    pr(c, 1, Some(SUITE_REFUSAL));
    statuses(c, 1, ci, false, RECHECK_DESC);
    checks(c, 1, &[("completed", Some("failure"))], CHECK_URL);
}
fn actions(c: &Case, cancelled: bool) {
    put(c,"action.json.1",&json!({"id":4242,"run_attempt":3,"status":"completed","conclusion":if cancelled {"cancelled"} else {"failure"},"head_sha":H}).to_string());
    let mut jobs = vec![
        json!({"name":"test-macos","status":"completed","conclusion":"cancelled","runner_id":0,"steps":[],"created_at":"2026-12-15T16:18:00Z","completed_at":"2026-12-15T16:18:15Z"}),
        json!({"name":"suite","status":"completed","conclusion":"failure","runner_id":10,"steps":[{"name":"Set up job","conclusion":"success","status":"completed"}],"created_at":"2026-12-15T16:18:15Z","completed_at":"2026-12-15T16:18:20Z"}),
    ];
    if cancelled {
        jobs.push(json!({"name":"test","status":"completed","conclusion":"cancelled","runner_id":11,"steps":[{"name":"Run tests","conclusion":"cancelled","status":"completed"}],"created_at":"2026-12-15T16:18:00Z","completed_at":"2026-12-15T16:18:10Z"}));
    }
    put(
        c,
        "jobs.json.1",
        &json!({"total_count":jobs.len(),"jobs":jobs}).to_string(),
    );
}
fn lost_error(head: &str) -> String {
    format!(
        "{me} refused: GitHub gave no runner to test-macos (run 4242, attempt 3) on PR #13\nWhy: GitHub ended each job above with no runner and no step, and no other job failed on its own at {head}; there is nothing in the code to fix, so {me} started no fix session and counted no CI round\nNext: run gh run rerun 4242 --failed, wait until the rerun ends, then run {me} run again: once the checks are green it runs shipcraft pr for the review and goes on\n",
        me = me!()
    )
}
fn lost_stdout(head: &str) -> String {
    let mut p = prefix(head, true);
    quoted(&mut p, SUITE_REFUSAL);
    p.push(format!("{me}: no runner at {head}: test-macos (run 4242, attempt 3); no fix session and no CI round",me=me!()));
    lines(&p)
}
#[test]
fn a_job_with_no_runner_stops_the_run() {
    let c = Case::new("no-runner");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    actions(&c, false);
    let out = invoke(&c);
    assert!(
        text(&out.stderr).starts_with(&format!(
            "{} refused: GitHub gave no runner to test-macos (run 4242, attempt 3) on PR #13\n",
            me!()
        )),
        "{out:?}"
    );
    let h = read(&c, "g1");
    let h = h.trim();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stderr), lost_error(h));
    assert_eq!(text(&out.stdout), lost_stdout(h));
    no_fix(&c);
    no_log_call(&c);
    let calls = read(&c, "gh.calls");
    assert!(!calls.contains("rerun"));
    assert!(calls.contains("api\nrepos/{owner}/{repo}/actions/runs/4242\n"));
    assert!(
        calls
            .contains("api\nrepos/{owner}/{repo}/actions/runs/4242/attempts/3/jobs?per_page=100\n")
    );
}
#[test]
fn a_run_cancelled_by_a_newer_push_opens_the_round() {
    let c = Case::new("no-runner-cancelled");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    actions(&c, true);
    pr(&c, 2, None);
    statuses(&c, 2, Some("success"), true, RECHECK_DESC);
    checks(&c, 2, &[("completed", Some("success"))], CHECK_URL);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let h = read(&c, "g1");
    let h = h.trim();
    let fixed = c.git(&["rev-parse", "HEAD"]);
    let mut p = prefix(h, true);
    quoted(&mut p, SUITE_REFUSAL);
    round(&mut p, h, 1);
    after_fix(&mut p, h, &fixed, false);
    finish(&mut p, &fixed, &format!("{RECHECK_DESC}; suite green"));
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(read(&c, "claude.runs"), "run\nrun\n");
    assert_eq!(rows(&c).iter().filter(|r| r["phase"] == "fix").count(), 2);
    assert!(!read(&c, "gh.calls").contains("rerun"));
}
#[test]
fn the_run_goes_on_after_the_job_ran() {
    let c = Case::new("no-runner-resume");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    actions(&c, false);
    let first = invoke(&c);
    assert!(
        text(&first.stderr).starts_with(&format!(
            "{} refused: GitHub gave no runner to test-macos (run 4242, attempt 3) on PR #13\n",
            me!()
        )),
        "{first:?}"
    );
    let h = read(&c, "g1");
    let h = h.trim();
    assert_eq!(text(&first.stderr), lost_error(h));
    assert_eq!(first.status.code(), Some(1));
    no_fix(&c);
    statuses(&c, 2, Some("success"), false, RECHECK_DESC);
    statuses(&c, 3, Some("success"), true, RECHECK_DESC);
    checks(&c, 2, &[("completed", Some("success"))], CHECK_URL);
    checks(&c, 3, &[("completed", Some("success"))], CHECK_URL);
    pr(&c, 2, None);
    // Fresh: view 1; resumed preflight: view 2; repeated shipcraft pr: view 3; merge: view 4.
    put(
        &c,
        "view.json.3",
        include_str!("fixtures/pr-view-13-open-made.json"),
    );
    put(
        &c,
        "view.json.4",
        include_str!("fixtures/pr-view-13-merged.json"),
    );
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let stdout = text(&out.stdout);
    assert_eq!(stdout.matches("shipcraft pr started").count(), 1);
    assert!(stdout.contains("review approved"));
    assert!(stdout.contains("done: item 901"));
    assert!(!stdout.contains("fix started"));
    no_fix(&c);
    no_log_call(&c);
    assert_eq!(read(&c, "shipcraft.prs"), "pr\npr\n");
    assert_eq!(read(&c, "gh.action"), "action\n");
}
