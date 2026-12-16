#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use serde_json::{Value, json};
use shipmaster_adapter_github::GhCli;
use shipmaster_core::{ActionsAttempt, ActionsJob, ActionsRuns, Sha, Timestamp, ToolError};
use std::fs;
use support::*;
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
fn run() -> Value {
    json!({"id":4242,"run_attempt":3,"head_sha":H,"status":"completed","conclusion":"failure"})
}
fn job() -> Value {
    json!({"name":"test-macos","status":"completed","conclusion":"cancelled","runner_id":0,"steps":[],"created_at":"2026-12-15T16:18:00Z","completed_at":"2026-12-15T16:18:15Z"})
}
fn jobs() -> Value {
    json!({"total_count":1,"jobs":[job()]})
}
fn cli(c: &Case, run: &str, jobs: &str, code: i32) -> GhCli {
    fs::write(c.root.join("run.json"), run).unwrap();
    fs::write(c.root.join("jobs.json"), jobs).unwrap();
    let program = c.script(
        "gh",
        &format!(
            r#"printf '%s\n' "$@" >> {calls}
[ "$#" = 2 ] && [ "$1" = api ] || exit 97
case "$2" in
'repos/{{owner}}/{{repo}}/actions/runs/4242') /bin/cat {run} ;;
'repos/{{owner}}/{{repo}}/actions/runs/4242/attempts/3/jobs?per_page=100') /bin/cat {jobs} ;;
*) exit 97 ;;
esac
[ {code} = 0 ] || printf 'HTTP 502: boom\n' >&2
exit {code}"#,
            calls = quote(&c.root.join("gh.calls")),
            run = quote(&c.root.join("run.json")),
            jobs = quote(&c.root.join("jobs.json"))
        ),
    );
    GhCli::with_program(&c.project, &program).with_environment(&[
        ("PATH", c.root.join("bin").to_str().unwrap()),
        ("HOME", c.home.to_str().unwrap()),
    ])
}
fn time(n: u8) -> Timestamp {
    Timestamp::parse(&format!("2026-12-15T16:18:{n:02}.000Z")).unwrap()
}
#[test]
fn an_attempt_is_the_run_then_its_jobs() {
    for runner in [json!(0), Value::Null, json!(42)] {
        for steps in [
            Value::Null,
            json!([]),
            json!([{"name":"Set up job","status":"completed","conclusion":"success"}]),
        ] {
            for running in [false, true] {
                let c = Case::new("actions-value");
                let mut r = run();
                let mut j = job();
                j["runner_id"] = runner.clone();
                j["steps"] = steps.clone();
                j["name"] = json!("test-\u{1b}macos\n");
                if running {
                    r["status"] = json!("in_progress");
                    r["conclusion"] = Value::Null;
                    j["status"] = json!("queued");
                    j["conclusion"] = Value::Null;
                    j["completed_at"] = json!("not read");
                }
                let data = json!({"total_count":1,"jobs":[j]});
                let gh = cli(&c, &r.to_string(), &data.to_string(), 0);
                let conclusion = if running { None } else { Some("failure") };
                let expected = ActionsAttempt::new(
                    4242,
                    3,
                    Sha::parse(H).unwrap(),
                    conclusion,
                    vec![ActionsJob::new(
                        "test-macos",
                        if running { None } else { Some("cancelled") },
                        runner == json!(42) || steps.as_array().is_some_and(|a| !a.is_empty()),
                        time(0),
                        if running { None } else { Some(time(15)) },
                    )],
                );
                let actual = gh.attempt(4242).unwrap();
                assert_eq!(actual, expected);
                assert_eq!(
                    (actual.run(), actual.attempt(), actual.conclusion()),
                    (4242, 3, conclusion)
                );
                assert_eq!(
                    fs::read_to_string(c.root.join("gh.calls")).unwrap(),
                    "api\nrepos/{owner}/{repo}/actions/runs/4242\napi\nrepos/{owner}/{repo}/actions/runs/4242/attempts/3/jobs?per_page=100\n"
                );
            }
        }
    }
    // GitHub can omit steps and completed_at for a queued job.
    let c = Case::new("actions-missing-optional");
    let mut r = run();
    r["status"] = json!("queued");
    r["conclusion"] = Value::Null;
    let mut j = job();
    j["status"] = json!("queued");
    j["conclusion"] = Value::Null;
    j.as_object_mut().unwrap().remove("steps");
    j.as_object_mut().unwrap().remove("completed_at");
    let gh = cli(
        &c,
        &r.to_string(),
        &json!({"total_count":1,"jobs":[j]}).to_string(),
        0,
    );
    assert_eq!(
        gh.attempt(4242),
        Ok(ActionsAttempt::new(
            4242,
            3,
            Sha::parse(H).unwrap(),
            None,
            vec![ActionsJob::new("test-macos", None, false, time(0), None)]
        ))
    );
}
fn failed(result: Result<ActionsAttempt, ToolError>) -> String {
    match result {
        Err(ToolError::Failed { what, detail }) => {
            assert_eq!(what, "gh api");
            detail
        }
        other => panic!("{other:?}"),
    }
}
#[test]
fn an_answer_out_of_shape_is_an_error() {
    let mut variants = vec![];
    for (key, value, detail) in [
        (
            "id",
            json!(4243),
            "`id` is not the run shipmaster asked for",
        ),
        (
            "id",
            Value::Null,
            "`id` is not the run shipmaster asked for",
        ),
        (
            "run_attempt",
            json!(0),
            "`run_attempt` is not a positive integer",
        ),
        (
            "run_attempt",
            json!(-1),
            "`run_attempt` is not a positive integer",
        ),
        (
            "run_attempt",
            json!(1.5),
            "`run_attempt` is not a positive integer",
        ),
        (
            "conclusion",
            Value::Null,
            "the run's `conclusion` does not fit its `status`",
        ),
        (
            "status",
            Value::Null,
            "the run's `conclusion` does not fit its `status`",
        ),
        (
            "status",
            json!("queued"),
            "the run's `conclusion` does not fit its `status`",
        ),
        (
            "head_sha",
            json!("short"),
            "`head_sha` is not a full commit id",
        ),
    ] {
        let mut r = run();
        r[key] = value;
        variants.push((r, jobs(), detail));
    }
    let mut r = run();
    r.as_object_mut().unwrap().remove("status");
    variants.push((
        r,
        jobs(),
        "the run's `conclusion` does not fit its `status`",
    ));
    for (key, value, detail) in [
        ("jobs", Value::Null, "`jobs` is not an array"),
        (
            "total_count",
            json!(2),
            "`total_count` is not the number of jobs gh gave",
        ),
        (
            "total_count",
            json!("1"),
            "`total_count` is not the number of jobs gh gave",
        ),
    ] {
        let mut j = jobs();
        j[key] = value;
        variants.push((run(), j, detail));
    }
    for (key, value, detail) in [
        ("name", Value::Null, "a job has no string `name`"),
        ("name", json!(7), "a job has no string `name`"),
        (
            "conclusion",
            Value::Null,
            "a job's `conclusion` does not fit its `status`",
        ),
        (
            "status",
            json!("in_progress"),
            "a job's `conclusion` does not fit its `status`",
        ),
        (
            "runner_id",
            json!("0"),
            "a job's `runner_id` is neither null nor an integer",
        ),
        (
            "runner_id",
            json!(1.5),
            "a job's `runner_id` is neither null nor an integer",
        ),
        (
            "steps",
            json!({}),
            "a job's `steps` is neither null nor an array",
        ),
        (
            "steps",
            json!(false),
            "a job's `steps` is neither null nor an array",
        ),
        (
            "created_at",
            json!("2026-12-15T16:18:00.000Z"),
            "a job's `created_at` is not a time",
        ),
        (
            "created_at",
            Value::Null,
            "a job's `created_at` is not a time",
        ),
        (
            "completed_at",
            json!("2026-12-15T16:18:15.000Z"),
            "a job's `completed_at` is not a time",
        ),
        (
            "completed_at",
            Value::Null,
            "a job's `completed_at` is not a time",
        ),
    ] {
        let mut j = jobs();
        j["jobs"][0][key] = value;
        variants.push((run(), j, detail));
    }
    for (key, detail) in [
        (
            "runner_id",
            "a job's `runner_id` is neither null nor an integer",
        ),
        ("status", "a job's `conclusion` does not fit its `status`"),
    ] {
        let mut j = jobs();
        j["jobs"][0].as_object_mut().unwrap().remove(key);
        variants.push((run(), j, detail));
    }
    variants.push((
        run(),
        json!({"total_count":101,"jobs":vec![job();100]}),
        "`total_count` is not the number of jobs gh gave",
    ));
    for (r, j, detail) in variants {
        let c = Case::new("actions-invalid");
        assert_eq!(
            failed(cli(&c, &r.to_string(), &j.to_string(), 0).attempt(4242)),
            detail
        );
    }
    for (r, j, code, expected) in [
        (
            "[]".into(),
            jobs().to_string(),
            0,
            "stdout is not a JSON object",
        ),
        (
            run().to_string(),
            "[]".into(),
            0,
            "stdout is not a JSON object",
        ),
        ("bad".into(), jobs().to_string(), 0, "stdout is not JSON:"),
        (run().to_string(), "bad".into(), 0, "stdout is not JSON:"),
        (
            run().to_string(),
            jobs().to_string(),
            1,
            "exit 1: HTTP 502: boom",
        ),
    ] {
        let c = Case::new("actions-output");
        assert!(failed(cli(&c, &r, &j, code).attempt(4242)).starts_with(expected));
    }
}
