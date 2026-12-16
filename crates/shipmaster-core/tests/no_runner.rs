use shipmaster_core::{ActionsAttempt, ActionsJob, RunnerLoss, Sha, Timestamp, no_runner};
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
fn head() -> Sha {
    Sha::parse(H).unwrap()
}
fn time(n: u8) -> Timestamp {
    Timestamp::parse(&format!("2026-12-15T16:18:{n:02}.000Z")).unwrap()
}
fn job(
    name: &str,
    conclusion: Option<&str>,
    runner: bool,
    created: u8,
    ended: Option<u8>,
) -> ActionsJob {
    ActionsJob::new(name, conclusion, runner, time(created), ended.map(time))
}
fn lost(name: &str) -> ActionsJob {
    job(name, Some("cancelled"), false, 0, Some(15))
}
fn suite(created: u8) -> ActionsJob {
    job("suite", Some("failure"), true, created, Some(20))
}
fn attempt(conclusion: Option<&str>, jobs: Vec<ActionsJob>) -> ActionsAttempt {
    ActionsAttempt::new(4242, 3, head(), conclusion, jobs)
}
fn judge(conclusion: Option<&str>, jobs: Vec<ActionsJob>, names: &[&str]) -> RunnerLoss {
    no_runner(&attempt(conclusion, jobs), head(), names)
}
fn losses(names: &[&str]) -> RunnerLoss {
    RunnerLoss::Lost(names.iter().map(|s| (*s).into()).collect())
}
#[test]
fn a_job_with_no_runner_is_lost() {
    for (mut jobs, names, expected) in [
        (
            vec![lost("test-macos"), suite(15)],
            vec!["suite"],
            vec!["test-macos"],
        ),
        (
            vec![lost("mac"), lost("linux"), suite(16)],
            vec!["suite"],
            vec!["mac", "linux"],
        ),
        (vec![lost("mac")], vec!["mac"], vec!["mac"]),
        (
            vec![lost("mac"), suite(15)],
            vec!["mac", "suite"],
            vec!["mac"],
        ),
    ] {
        jobs.push(job("ok", Some("success"), true, 0, Some(14)));
        assert_eq!(
            judge(Some("failure"), jobs.clone(), &names),
            losses(&expected)
        );
        jobs.push(job("skipped", Some("skipped"), false, 0, Some(30)));
        jobs.push(job("neutral", Some("neutral"), true, 0, Some(14)));
        assert_eq!(judge(Some("failure"), jobs, &names), losses(&expected));
    }
}
#[test]
fn a_real_failure_is_never_a_lost_runner() {
    for (conclusion, jobs, names) in [
        (
            "failure",
            vec![
                lost("mac"),
                suite(15),
                job("test", Some("failure"), true, 0, Some(10)),
            ],
            vec!["suite"],
        ),
        (
            "failure",
            vec![job("mac", Some("cancelled"), true, 0, Some(15)), suite(15)],
            vec!["suite"],
        ),
        (
            "failure",
            vec![job("mac", Some("timed_out"), false, 0, Some(15)), suite(15)],
            vec!["suite"],
        ),
        ("cancelled", vec![lost("mac"), suite(15)], vec!["suite"]),
        (
            "cancelled",
            vec![
                lost("mac"),
                suite(15),
                job("test", Some("cancelled"), true, 0, Some(10)),
            ],
            vec!["suite"],
        ),
        (
            "failure",
            vec![job("test", Some("failure"), true, 0, Some(10)), suite(15)],
            vec!["suite"],
        ),
        ("failure", vec![lost("mac"), suite(15)], vec!["absent"]),
        (
            "failure",
            vec![
                job("suite", Some("success"), true, 0, Some(10)),
                job("test", Some("failure"), true, 0, Some(11)),
            ],
            vec!["suite"],
        ),
    ] {
        assert_eq!(judge(Some(conclusion), jobs, &names), RunnerLoss::Other);
    }
    let a = ActionsAttempt::new(
        4242,
        3,
        Sha::parse(&"a".repeat(40)).unwrap(),
        Some("failure"),
        vec![lost("mac"), suite(15)],
    );
    assert_eq!(no_runner(&a, head(), &["suite"]), RunnerLoss::Other);
}
#[test]
fn the_check_must_have_waited_for_the_lost_job() {
    for (created, ended, expected) in [
        (15, 15, losses(&["mac"])),
        (14, 15, RunnerLoss::Other),
        (15, 16, RunnerLoss::Other),
    ] {
        assert_eq!(
            judge(
                Some("failure"),
                vec![
                    lost("mac"),
                    suite(created),
                    job("ok", Some("success"), true, 0, Some(ended))
                ],
                &["suite"]
            ),
            expected
        );
    }
    for names in [vec!["suite"], vec!["suite", "mac"]] {
        assert_eq!(
            judge(
                Some("failure"),
                vec![
                    job("mac", Some("cancelled"), false, 16, Some(15)),
                    suite(16)
                ],
                &names
            ),
            RunnerLoss::Other
        );
        assert_eq!(
            judge(
                Some("failure"),
                vec![
                    job("mac", Some("cancelled"), false, 15, Some(15)),
                    suite(15)
                ],
                &names
            ),
            losses(&["mac"])
        );
    }
    assert_eq!(
        judge(
            Some("failure"),
            vec![job("mac", Some("cancelled"), false, 16, Some(15))],
            &["mac"]
        ),
        losses(&["mac"])
    );
}
#[test]
fn a_run_with_no_conclusion_is_running() {
    for jobs in [
        vec![lost("mac"), suite(15)],
        vec![job("suite", None, false, 0, None)],
    ] {
        assert_eq!(judge(None, jobs, &["suite"]), RunnerLoss::Running);
    }
    assert_eq!(
        judge(
            None,
            vec![
                lost("mac"),
                suite(15),
                job("test", Some("failure"), true, 0, Some(10))
            ],
            &["suite"]
        ),
        RunnerLoss::Other
    );
    for conclusion in [Some("success"), None] {
        assert_eq!(
            judge(
                conclusion,
                vec![job("suite", Some("success"), true, 0, Some(20))],
                &["suite"]
            ),
            RunnerLoss::Passed
        );
    }
    assert_eq!(
        judge(
            Some("failure"),
            vec![
                job("suite", Some("success"), true, 0, Some(15)),
                lost("mac")
            ],
            &["suite", "mac"]
        ),
        RunnerLoss::Passed
    );
}
