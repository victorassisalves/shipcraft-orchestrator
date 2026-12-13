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
#[test]
fn a_failed_suite_check_opens_a_ci_round_with_githubs_log() {
    let c = Case::new("github-round");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    pr(&c, 2, None);
    statuses(&c, 2, Some("success"), true, RECHECK_DESC);
    checks(&c, 2, &[("completed", Some("success"))], CHECK_URL);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let g = read(&c, "g1").trim_end().to_owned();
    let f = c.git(&["rev-parse", "HEAD"]);
    let mut p = prefix(&g, true);
    quoted(&mut p, SUITE_REFUSAL);
    round(&mut p, &g, 1);
    after_fix(&mut p, &g, &f, false);
    finish(&mut p, &f, &format!("{RECHECK_DESC}; suite green"));
    assert_eq!(text(&out.stdout), lines(&p));
    assert!(!text(&out.stdout).contains(&format!("ci passed at {g}")));
    let prompt = read(&c, "claude.fix-prompt.1");
    let path = c.project.join(".git/orq/github-ci-4242.log");
    assert!(prompt.contains(&format!("GitHub check suite failed at {g}: {CHECK_URL}\n")));
    assert!(prompt.contains(&format!("GitHub's CI log of Actions run 4242: {} (its failed steps, as gh run view 4242 --log-failed prints them; read it there; {me} does not copy it)", path.display(), me = me!())));
    assert!(!prompt.contains("SECRET_TOKEN"));
    assert_eq!(fs::read_to_string(path).unwrap(), LOG);
    let fix: Vec<Value> = rows(&c)
        .into_iter()
        .filter(|row| row["phase"] == "fix")
        .collect();
    assert_eq!(fix.len(), 2);
    assert_eq!(fix[0]["kind"], "start");
    assert_eq!(fix[0]["reason"], "ci");
    assert_eq!(fix[0]["head"], g);
    assert_eq!(fix[1]["kind"], "end");
    assert_eq!(fix[1]["result"], "ok");
    assert_eq!(fix[1]["fix_commit"], f);
    assert_eq!(read(&c, "gh.checks"), "checks\nchecks\n");
    assert_eq!(read(&c, "gh.calls").matches("--log-failed").count(), 1);
}
#[test]
fn a_check_not_green_when_shipcraft_gave_up_is_a_ci_failure() {
    for (runs, state) in [
        (vec![("in_progress", None)], "pending"),
        (vec![], "missing"),
        (
            vec![("completed", Some("success")), ("queued", None)],
            "pending",
        ),
    ] {
        let c = Case::new("github-timeout");
        prepare(&c, RECHECK, None);
        pr(&c, 1, Some(TIMEOUT_REFUSAL));
        statuses(&c, 1, Some("success"), false, RECHECK_DESC);
        checks(&c, 1, &runs, CHECK_URL);
        let out = invoke(&c);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let g = read(&c, "g1").trim_end().to_owned();
        let mut p = prefix(&g, true);
        quoted(&mut p, TIMEOUT_REFUSAL);
        assert_eq!(text(&out.stdout), lines(&p));
        assert_eq!(
            text(&out.stderr),
            format!(
                "{me} refused: GitHub CI was not green at {g} on PR #13\nWhy: shipcraft/ci success, suite {state}; {me} counts a check that is not green after shipcraft pr as a CI failure, and starts a fix session only for a failed one\nNext: check the checks of PR #13 on {U}, then run shipcraft pr on {BRANCH} again (it waits up to [execution] ci_timeout) and merge it yourself with shipcraft merge 13\n",
                me = me!()
            )
        );
        no_fix(&c);
        no_log_call(&c);
    }
}
#[test]
fn a_failed_recheck_stops_without_a_fix_session() {
    let c = Case::new("github-red-recheck");
    prepare(&c, RECHECK, None);
    pr(&c, 1, Some(RECHECK_REFUSAL));
    statuses(&c, 1, Some("failure"), false, RECHECK_DESC);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let g = read(&c, "g1").trim_end().to_owned();
    let mut p = prefix(&g, true);
    quoted(&mut p, RECHECK_REFUSAL);
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: GitHub's shipcraft/ci re-check did not pass on PR #13\nWhy: shipcraft/ci is failure at {g}: {RECHECK_DESC}; with [execution] suite_checks it re-checks the PR's commits (locks, sealed files), which a fix session does not change\nNext: read the GitHub Actions run that posted shipcraft/ci at {g} (gh run list --commit {g}), fix what it reports on {BRANCH} as AGENTS.md says, then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13\n",
            me = me!()
        )
    );
    no_fix(&c);
    no_log_call(&c);
    assert!(!read(&c, "gh.calls").contains("check-runs"));
}
#[test]
fn the_ci_cap_in_recheck_mode_points_to_githubs_log() {
    let c = Case::new("github-cap");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    pr(&c, 2, Some(SUITE_REFUSAL));
    statuses(&c, 2, Some("success"), false, RECHECK_DESC);
    checks(&c, 2, &[("completed", Some("failure"))], CHECK_URL);
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let g = read(&c, "g1").trim_end().to_owned();
    let f = c.git(&["rev-parse", "HEAD"]);
    let mut p = prefix(&g, true);
    quoted(&mut p, SUITE_REFUSAL);
    round(&mut p, &g, 1);
    after_fix(&mut p, &g, &f, true);
    quoted(&mut p, SUITE_REFUSAL);
    round(&mut p, &f, 2);
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: item 901 reached its CI round cap on PR #13 (2 failures in a row)\nWhy: GitHub check suite failed at {f}; {me} starts no fix session past the cap, and the item waits for a person\nNext: read the failed check's log on GitHub (gh run view 4242 --log-failed) and fix the failure on {BRANCH} as AGENTS.md says, then run shipcraft pr on {BRANCH} and merge it yourself with shipcraft merge 13\n",
            me = me!()
        )
    );
    assert_eq!(read(&c, "claude.runs"), "run\nrun\n");
}
#[test]
fn a_failed_check_without_a_log_is_refused() {
    for (n, ci) in [Some("success"), Some("pending"), None, Some("success")]
        .into_iter()
        .enumerate()
    {
        let c = Case::new("github-missing-log");
        prepare(&c, RECHECK, None);
        failed_first(&c, ci);
        put(&c, "runlog.code", "1");
        put(&c, "runlog.err", "failed to get run log: log not found\n");
        if n == 3 {
            checks(
                &c,
                1,
                &[("completed", Some("failure"))],
                "https://example.invalid/check/301",
            );
        }
        let out = invoke(&c);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let g = read(&c, "g1").trim_end().to_owned();
        let mut p = prefix(&g, true);
        quoted(&mut p, SUITE_REFUSAL);
        round(&mut p, &g, 1);
        assert_eq!(text(&out.stdout), lines(&p));
        let refusal = if n == 3 {
            format!(
                "{me} refused: no GitHub CI log at {g}\nWhy: GitHub check suite failed at {g}, and no failed check names a GitHub Actions run\n",
                me = me!()
            )
        } else {
            concat!(
                me!(),
                " refused: gh run view failed\nWhy: exit 1: failed to get run log: log not found\n"
            )
            .into()
        };
        assert_eq!(text(&out.stderr), format!("{refusal}{}", log_next()));
        no_fix(&c);
        assert!(!c.project.join(".git/orq/github-ci-4242.log").exists());
        if n == 3 {
            no_log_call(&c);
        }
    }
}
#[test]
fn a_local_base_config_reads_shipcraft_ci_alone() {
    let c = Case::new("github-local-control");
    prepare(&c, "ci = \"local\"", Some(RECHECK));
    pr(&c, 1, None);
    statuses(&c, 1, Some("success"), true, "on this machine: CI passed");
    put(
        &c,
        "view.json.2",
        include_str!("fixtures/pr-view-13-merged.json"),
    );
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
    let g = read(&c, "g1").trim_end().to_owned();
    let mut p = prefix(&g, false);
    finish(&mut p, &g, "on this machine: CI passed");
    assert_eq!(text(&out.stdout), lines(&p));
    assert!(!read(&c, "gh.calls").contains("check-runs"));
    no_log_call(&c);
}
#[test]
fn a_failed_check_without_a_log_beside_one_with_a_log_is_refused() {
    let c = Case::new("github-mixed-missing-log");
    prepare(&c, RECHECK, None);
    failed_first(&c, Some("success"));
    put(
        &c,
        "checks.json.1",
        &json!({
            "total_count": 2,
            "check_runs": [
                {
                    "id": 301,
                    "name": "suite",
                    "status": "completed",
                    "conclusion": "failure",
                    "details_url": CHECK_URL,
                    "html_url": CHECK_URL
                },
                {
                    "id": 302,
                    "name": "suite",
                    "status": "completed",
                    "conclusion": "failure",
                    "details_url": "https://example.invalid/check/302",
                    "html_url": "https://example.invalid/check/302"
                }
            ]
        })
        .to_string(),
    );
    let out = invoke(&c);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let g = read(&c, "g1").trim_end().to_owned();
    let mut p = prefix(&g, true);
    quoted(&mut p, SUITE_REFUSAL);
    round(&mut p, &g, 1);
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: no GitHub CI log at {g}\nWhy: GitHub check suite failed at {g}, and a failed check names no GitHub Actions run\n{}",
            log_next(),
            me = me!()
        )
    );
    no_fix(&c);
    no_log_call(&c);
    assert!(!c.project.join(".git/orq/github-ci-4242.log").exists());
}

#[test]
fn a_failed_status_beside_a_failed_actions_run_is_refused() {
    let c = Case::new("github-mixed-status-missing-log");
    prepare(
        &c,
        "ci = \"github\"\nsuite_checks = [\"status-only\", \"suite\"]",
        None,
    );
    let gh = c.root.join("bin/gh");
    let script = fs::read_to_string(&gh).unwrap().replace(
        "case \"$2\" in",
        "case \"$2\" in\n *'check_name=status-only&'*) printf '%s' '{\"total_count\":0,\"check_runs\":[]}'; exit 0 ;;",
    );
    fs::write(gh, script).unwrap();
    failed_first(&c, Some("success"));
    let mut status: Value = serde_json::from_str(&read(&c, "status.json.1")).unwrap();
    status["statuses"].as_array_mut().unwrap().push(json!({
        "context": "status-only",
        "state": "failure",
        "description": "external CI failed"
    }));
    status["total_count"] = json!(2);
    put(&c, "status.json.1", &status.to_string());
    pr(&c, 2, None);
    statuses(&c, 2, Some("success"), true, RECHECK_DESC);
    checks(&c, 2, &[("completed", Some("success"))], CHECK_URL);

    let out = invoke(&c);
    assert_eq!(
        out.status.code(),
        Some(1),
        "stdout: {}\nstderr: {}",
        text(&out.stdout),
        text(&out.stderr)
    );
    let g = read(&c, "g1").trim_end().to_owned();
    let mut p = prefix(&g, true);
    quoted(&mut p, SUITE_REFUSAL);
    p.push(format!(
        "{me}: ci failed at {g}: GitHub check status-only, suite failed (round 1 of 2)",
        me = me!()
    ));
    assert_eq!(text(&out.stdout), lines(&p));
    assert_eq!(
        text(&out.stderr),
        format!(
            "{me} refused: no GitHub CI log at {g}\nWhy: GitHub check status-only, suite failed at {g}, and a failed check names no GitHub Actions run\n{}",
            log_next(),
            me = me!()
        )
    );
    no_fix(&c);
    no_log_call(&c);
    assert!(!c.project.join(".git/orq/github-ci-4242.log").exists());
}
