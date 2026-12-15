# Item 136: A job GitHub gave no runner is not a CI failure

Lane: behavior
Area: app, ci, fix, github, run
Branch: item/136-no-runner-is-not-a-failure
Fixes release: shipcraft-orchestrator-v0.44.0

This is a fix of shipped behavior: item 118 reads every failed suite check as a failure of the code. The RED runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.44.0`.

What changes:
- When a named suite check failed only because GitHub gave a job no runner, shipmaster starts no fix session and counts no CI round. It says so in the log, and stops with a refusal that names the job and the command that reruns it.
- When that job ran in the end, or while its rerun still runs, `shipmaster run` goes on by itself: a resumed PR with no failed check, and with a suite check or the review still to come, runs `shipcraft pr` again, which waits for them, instead of refusing.
- Every other CI failure is handled as today.

Order and release: this item, then item 137, which makes shipmaster ask for the rerun itself. This item only reads from GitHub and is useful alone. Numbers 136 to 139 are taken by four items drafted together (138: `pending` and merged PRs; 139: what `shipcraft check` printed). No mechanical pre-item is needed.

Status: draft by Claude, 2026-12-15. The pre-RED gate passed on 2026-12-15, in a scratch clone at 63af31b: at the RED 14 of the 17 cases fail and the controls 2, 9 and 16 pass; at the GREEN the whole workspace suite passes (1,570 cases), with no existing test file changed. Every size and every "Fails at RED" below is measured.
- choice 1: the release. Item 118 is 1719266, and the first tag that holds it is `shipcraft-orchestrator-v0.44.0`. No time of the first report is recorded, so there is no `--reported-at`. Choice 8 corrects an older refusal, of the resume of item 013; one lock holds one release, and the tag is that of the main part.
- choice 2: "no runner" is read from the run's jobs, not from the words of a log or of an annotation. Those are free text, and the log's words belong to one workflow.
- choice 3: "cancelled, no runner, no step" is not enough. A queued job that a newer push cancelled has the same shape (fact 3). So the run's own conclusion must be `failure`, not `cancelled`.
- choice 4: the named check itself ran and failed, because it reports on the other jobs. It is set aside only when it was created at or after the moment the lost job ended, and when the lost job was the last one to end (fact 4). A check that ran its own tests beside the lost job was created before, and stays a real failure. So does a check that a person reran alone: the lost job is then one of an earlier attempt, which the check did not wait for.
- choice 5: when in doubt, today's path. A read that fails, or a shape shipmaster does not know, opens the fix round as today, with no new line. A wasted session is better than a hidden failure.
- choice 6: the judgement comes before the round is counted. So no fix row is written, the CI cap is not touched, and `shipmaster pending` shows `pr_stage`, not `refused`.
- choice 7: a run that GitHub has not ended yet is read again, up to 3 reads, one poll apart (30 s). The check can end up to 3 s before its run (fact 5). Each read takes the statuses and the checks again too, since a rerun can start or end meanwhile.
- choice 8: a resumed PR with a missing review runs `shipcraft pr` in both CI modes. Today's refusal there says `shipcraft pr exited 0`, and that command did not run. With `suite_checks` the same holds for a check that is missing or pending: during a rerun GitHub shows no suite check at all (fact 11), and `shipcraft pr` waits for one, up to the project's `ci_timeout`.

Open decisions for Victor (the recommended answer is what this file does):
- (a) choice 5: an unreadable answer opens the fix round as today, against a refusal for a person.
- (b) choice 8: both CI modes, against only the mode with `suite_checks`; and a missing or pending suite check too, against item 118's refusal there.
- (c) choice 1: a fix of `shipcraft-orchestrator-v0.44.0`, against a new behavior with no release line.

Sources: items 015, 020, 034, 078, 098 and 118; `docs/specs/spec-04-cli.md`; ADR-004 and ADR-009; `.github/workflows/ci.yml`; the public data of this repository's Actions runs.

## Discovery card

- Problem:
  - On 2026-12-14 and 15 GitHub gave the macOS job no runner on PRs 168, 171, 175 and 178. After 15 minutes the job ended `cancelled`, and the required `suite` check failed.
  - For the items it was running, shipmaster read a code failure and spent a fix session and a CI round. The session had nothing to change, and the run stopped.
- Success signal:
  - A run whose only fault is a job with no runner ends with no fix row, no CI round and a refusal that names the job.
  - After the job ran, one `shipmaster run` takes the item to the merge wait.
  - A run with a real failure opens the same round as today, with the same lines.
- Out of this item:
  - asking GitHub for a rerun (item 137);
  - the cause of the 15 minutes, and the workflow file;
  - CI modes with no `suite_checks`.
- Process:
  - Pre-RED gate in a scratch clone (done): build the RED and the GREEN, and measure the sizes and each "Fails at RED". It also had to:
    - run every locked case of `run_github_ci.rs`, `run_with_fixes.rs`, `run_resumable.rs`, `run_resume.rs` and `run_fix.rs` against the GREEN, to show that choice 8 changes none of them;
    - call the new adapter read and `no_runner` on the runs of fact 10 and compare the answers with it (reads only).
  - The RED runs `cargo fmt` and clippy first, then the `--fix` command above.
  - RED stubs: the types of Frozen interface; `no_runner` gives `RunnerLoss::Other`; `GhCli::attempt` gives `Failed` with `what` `gh api` and `detail` `not implemented`; `with_actions_runs` keeps nothing.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Code facts were read at a8dc923, and hold at 63af31b. Run facts were read from GitHub's public API on 2026-12-15. `<attempt>/jobs` is `repos/{owner}/{repo}/actions/runs/<run>/attempts/<n>/jobs`.

1. The lost job. In 7 attempts (49394670478 attempts 1 and 2, 49584178998 attempts 1 and 2, 49604116046 attempts 1 and 2, 49632767144 attempt 1), `test-macos` has `status` `completed`, `conclusion` `cancelled`, `runner_id` 0, `runner_name` empty and `steps` `[]`. The attempt's conclusion is `failure`. Its other jobs are `success`, but for `suite`, which is `failure` with a runner and 3 steps.
2. A real failure. Run 49098249430 has `test` at `failure` with a runner and 10 steps, and a `suite` with the same shape as in fact 1.
3. A run cancelled by a newer push. In 49612373325 `test-macos` has exactly the shape of fact 1 and `suite` is `failure`, but the attempt's conclusion is `cancelled`, and `test` is `cancelled` with a runner and 10 steps.
4. Times, in the same 7 attempts. `suite`'s `created_at` is the second in which `test-macos` ended, or the next one. `test-macos` is the last of the other jobs to end. In a later attempt GitHub lists the jobs that passed before with their old `completed_at` and a new `created_at`. That a lost job is carried in the same way, when a person reruns only another job, is an assumption: no such attempt was seen.
5. The run's `updated_at` is 0 to 3 s after `suite` ended, in the same 7 attempts. Shipcraft stops at the first failed check, so shipmaster can read the run before GitHub ends it. Not observed live.
6. `Judge::recheck` collects the failed check runs, reports the CI failure and opens the round (`crates/shipmaster-core/src/pr.rs:487-505`). The adapter reads every completed conclusion but `success` as a failure (`crates/shipmaster-adapter-github/src/lib.rs:437-441`). Nothing reads a run's jobs.
7. On a resume with an open PR, `PrStage::resume` judges and does not call `shipcraft pr` (`pr.rs:942-968`). With CI green and no `shipcraft/review`, `no_result` refuses (`pr.rs:393-410`). The only locked case found for that text is `missing_pending_refused_and_duplicate_statuses_follow_table` (core, `run_pr.rs`), which is a fresh run. This is a text search; the gate confirmed it.
8. The fake `gh` of `run_github_ci.rs` exits 97 for any call it does not know. The new read therefore fails there, and choice 5 keeps those cases as they are.
9. The wait between two reads uses the port `Clock` and the `poll` argument, 30 s in the program (`crates/shipmaster-app/src/run.rs:39`). So a case that waits belongs to the core's tests, not to the CLI's.
10. The gate's adapter read and `no_runner` were run on 20 real attempts, with the failed names `suite`, then `test-macos` and `suite`; both gave the same answers, and the same as a script written from the rules before the gate. The 7 of fact 1, attempts 1 and 2 of 49648479539, and three runs on main with no rerun (49603971999, 49585502309 and 49581080281) give `Lost` with `test-macos`. The last attempts of the 4 runs of fact 1, which ended `success`, give `Passed`. Attempt 3 of 49648479539 gave the script `Running` while it ran; it ended `success` since, and gives the gate `Passed`. So the gate saw no live `Running`. The runs of facts 2 and 3, and 49600747731, give `Other`. In 49600747731, which a newer push cancelled, every other job had ended well: only the conclusion `cancelled` tells it from a lost runner.
11. While attempt 3 of run 49648479539 was in progress, `check-runs?check_name=suite&filter=latest` gave no check run, and `filter=all` gave the two failed ones of attempts 1 and 2. A reviewer read the same while the attempt was queued. Shipmaster and Shipcraft both read with `filter=latest`. So a resume during a rerun ends today in item 118's `GitHub CI was not green … suite missing`. The first moments after the request were not measured.
12. `shipcraft pr` waits for a missing or pending suite check up to `ci_timeout`, and stops at once on a failed one (`wait_github_ci`, `nucleo/src/pr.rs`, Shipcraft v2.99.0, commit ea7b681).

## Behavior

### `shipmaster-core`: the judgement

It runs when at least one named check failed, after the `shipcraft/ci` refusal and before the CI failure is reported.

1. It applies only if every failed check is a check run that names an Actions run. A failed commit status, or a check run with no run, gives today's round and no new read.
2. Each distinct run is read once, in order. A read that fails gives today's round.
3. `no_runner` judges each run, with the names of the failed checks of that run:
   1. The attempt's head is not the judged head: `Other`.
   2. A name has no job in the attempt that failed or ended `success`, and the attempt has a conclusion: `Other`.
   3. A *lost* job is `cancelled` with no runner and no step. A job that is `success`, `skipped` or `neutral`, or has no conclusion yet, did not fail. Every other job failed.
   4. A failed job that is not lost must have the name of a failed check and the conclusion `failure`. Take the jobs that have ended and are not `skipped`, without the named jobs that failed and are not lost: a lost one must have the latest end (a tie is enough) and must not have been created after that end, and this job must be created at or after it. Else: `Other`. A lost job created after its own end is one GitHub carried from an earlier attempt; with no such check to judge, it is still lost. A lost job counts here also when it is a named check itself.
   5. A name has a job that ended `success` and none that failed: `Passed`. The check was read before a rerun ended.
   6. The attempt has no conclusion yet: `Running`.
   7. The conclusion is not `failure`, or no job is lost: `Other`.
   8. Else `Lost`, with the names of the lost jobs in GitHub's order.
4. One `Other` gives today's round at once. Else all are `Lost`, and it refuses. Else shipmaster judges afresh: it reads the statuses, the checks and the runs again, after one `poll`. The `has not ended` line is printed only when a run is `Running`.
5. There are at most 3 reads in all. On the third, a `Running` refuses, and else a `Passed` gives today's round.
6. When a fresh read finds no failed check, shipmaster goes on as on a resumed PR (below), also in a fresh run. What it does depends on the review:
   - Missing: the second `shipcraft pr` runs, and what that one leaves is judged as in a fresh run. If it refused and left no result, its own refusal is the run's; if it exited 0 and the review is still missing, the refusal is today's `no shipcraft/review result`. The first refusal no longer counts.
   - Approved: if this run's `shipcraft pr` refused, the second one runs too, because shipmaster does not read why the first refused, and only Shipcraft can say that the PR is ready. Shipcraft gives again the verdict of an earlier review of the same diff, title and body (`earlier_verdict`, `nucleo/src/pr.rs`, commit ea7b681), so this starts no new review. If the second refuses too, its refusal is the run's. If no `shipcraft pr` of this run refused, the run goes to the merge wait.
   - Pending: Shipcraft's refusal is the run's refusal, or today's `no shipcraft/review result` on a resumed PR.
   - A run that went on at this head already never does so again: what its last `shipcraft pr` left is judged as after the second one above.

Neither refusal reports a CI failure, writes a journal row or sends a notice. Shipcraft's refusal is quoted before them, as before every refusal of shipmaster. The same judgement runs on a resumed PR.

### `shipmaster-core`: the resumed PR

On a resume with the PR open at HEAD, shipmaster goes on with `shipcraft pr`, as for a PR at the head a fix judged, in two cases:
- CI passed and the head has no `shipcraft/review` status. The `ci passed` line is printed by both readings.
- With `suite_checks`: nothing failed, and `shipcraft/ci` or a named check is missing or pending.

It does so once for a head: the `shipcraft pr` of a fresh run does not count, so a fresh run that goes on after a new read runs it twice at one head. The CI pass read before it is not reported to the item's state, or a check that then fails would count no round. What that `shipcraft pr` leaves is judged as in a fresh run, so a check or a review still missing is refused as today. A review that is `pending` with CI green is refused as today, with no `shipcraft pr` (L6).

That `shipcraft pr` writes the PR's title and body again with the ones shipmaster generates, as it does after a fix. So what a person changed in them is lost, where the run used to refuse and change nothing.

### `shipmaster-adapter-github`

`attempt` makes two reads: the run, then the jobs of the attempt that answer names. It never writes.

A job's `name` loses its control characters, as a check run's does: it is printed, and it is compared with the check names.

GitHub's times have no milliseconds, and `Timestamp::parse` takes only the 24-byte form with them (`crates/shipmaster-core/src/journal.rs`). So the adapter accepts exactly the 20-byte form, puts `.000` before the `Z`, and then parses.

### `shipmaster-app`

`run_item` adds `.with_actions_runs(&gh)`.

### Docs (the GREEN's edits)

- `README.md`, the bullet on `suite_checks`: a check that failed only because GitHub gave a job no runner starts no fix session (item 136).
- `docs/specs/spec-02-journal-resume.md`, the bullet on the start: a resumed item whose open PR has no failed check, and waits for a suite check or for its review, runs `shipcraft pr` again (item 136).

## Frozen interface

```rust
// shipmaster_core
/// One job of an attempt. `got_runner` is true when it has a runner or at least one step.
pub struct ActionsJob { /* private */ }
impl ActionsJob {
    pub fn new(name: &str, conclusion: Option<&str>, got_runner: bool,
        created: Timestamp, completed: Option<Timestamp>) -> ActionsJob;
}
/// The last attempt of an Actions run. `conclusion` is `None` until GitHub ends it.
pub struct ActionsAttempt { /* private */ }
impl ActionsAttempt {
    pub fn new(run: u64, attempt: u32, head: Sha, conclusion: Option<&str>,
        jobs: Vec<ActionsJob>) -> ActionsAttempt;
    pub fn run(&self) -> u64;
    pub fn attempt(&self) -> u32;
    pub fn conclusion(&self) -> Option<&str>;
}
#[non_exhaustive]
pub enum RunnerLoss { Lost(Vec<String>), Running, Passed, Other }
/// Pure. `names`: the failed checks of this run.
pub fn no_runner(attempt: &ActionsAttempt, head: Sha, names: &[&str]) -> RunnerLoss;
/// Port: an Actions run's jobs. Never writes. Never gains a required method.
pub trait ActionsRuns { fn attempt(&self, run: u64) -> Result<ActionsAttempt, ToolError>; }
impl<'a> FixPorts<'a> { pub fn with_actions_runs(mut self, runs: &'a dyn ActionsRuns) -> FixPorts<'a>; }

// shipmaster_adapter_github
impl ActionsRuns for GhCli { /* … */ }
```

The three types derive `Debug`, `Clone`, `PartialEq` and `Eq`. Without `with_actions_runs` no run is read and a failed check opens today's round. The resumed PR's two cases do not depend on it.

The two calls, each with one argument after `api`:

```text
gh api repos/{owner}/{repo}/actions/runs/<run>
gh api repos/{owner}/{repo}/actions/runs/<run>/attempts/<n>/jobs?per_page=100
```

`{owner}` and `{repo}` are gh's own placeholders, sent as written. What is read, and so what a fake `gh` must print:

- The run, one object: `id` (equal to `<run>`), `run_attempt` (a positive integer), `status` (a string; a missing one does not fit any `conclusion`), `conclusion` (a string exactly when `status` is `completed`, else `null`), `head_sha` (a full commit id; in a CLI case it must be the checkout's HEAD).
- The jobs, one object: `total_count`, equal to the length of `jobs`. Each job: `name` (a string, kept without its control characters), `status`, `conclusion` (as above), `runner_id` (an integer or `null`; 0 and `null` are no runner; missing is an error), `steps` (an array; missing or `null` is none), `created_at`, and `completed_at` (a time when the job is completed, else not read). A time has the form `2026-12-15T16:18:51Z`.

An error is `ToolError::Failed` with `what` `gh api`, and one of these `detail`s, or the existing texts for a failed exit, output that is not a JSON object, and `head_sha`:

- `` `id` is not the run shipmaster asked for ``
- `` `run_attempt` is not a positive integer ``
- `` the run's `conclusion` does not fit its `status` ``
- `` `jobs` is not an array ``
- `` `total_count` is not the number of jobs gh gave ``
- `` a job has no string `name` ``
- `` a job's `conclusion` does not fit its `status` ``
- `` a job's `runner_id` is neither null nor an integer ``
- `` a job's `steps` is neither null nor an array ``
- `` a job's `created_at` is not a time `` and `` a job's `completed_at` is not a time ``

New lines on stdout. `<h>` is the full judged head, and `<jobs>` is each run's lost jobs, `<name>, <name> (run <run>, attempt <n>)`, runs joined by `; `:

```text
shipmaster: no runner at <h>: <jobs>; no fix session and no CI round
shipmaster: run <run> has not ended at <h>; reading it again in <poll> s
```

The order on a fresh run is: `pr #<n> …`; then, for each wait on a `Running` run, one `has not ended` line, which names the first run that has not ended; then the quote of Shipcraft's refusal (`shipcraft pr refused:` and its lines), once; then the `no runner at` line when the run is lost; then the refusal on stderr. The third read prints no `has not ended` line, and a `Passed` prints none. When shipmaster goes on instead, the quote comes before the second `shipcraft pr started` line. With the review approved, the `review approved` line is printed only after the second `shipcraft pr`. On a resumed PR the order is the same, with no quote of its own; a `shipcraft pr` it went on with and that refuses is quoted.

Refusals, exit 1:

| When | Line 1, after `shipmaster refused: ` | Why | Next |
|---|---|---|---|
| Lost | `GitHub gave no runner to <jobs> on PR #<n>` | `GitHub ended each job above with no runner and no step, and no other job failed on its own at <h>; there is nothing in the code to fix, so shipmaster started no fix session and counted no CI round` | `run <reruns>, wait until the rerun ends, then run shipmaster run again: once the checks are green it runs shipcraft pr for the review and goes on` |
| Running, third read | `Actions run <run> has not ended at <h> on PR #<n>` | `<names> failed, and GitHub gives the run no conclusion yet, so shipmaster cannot tell a failed test from a job with no runner; it started no fix session and counted no CI round` | `wait until the run ends (gh run watch <run>), then run shipmaster run again` |

`<names>` is the failed checks joined by `, `. `<reruns>` is `gh run rerun <run> --failed` for each run, joined by ` && `.

Unchanged: every flag, every JSON document and golden file, every journal row, `CheckRun`, `GithubChecks`, `Hosting`, and every line of a real CI failure.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/no_runner.rs` (new):

1. `a_job_with_no_runner_is_lost`: the attempt of fact 1; two lost jobs, in order; a named check that is itself the lost job, alone and beside a named `suite`; a `skipped` job that ends last; a `neutral` job beside the lost one. Fails at RED.
2. `a_real_failure_is_never_a_lost_runner`: each gives `Other`: `test` failed beside a lost job; a job cancelled with a runner, or with steps; `timed_out`; the runs of fact 3 and of 49600747731 (fact 10), where only the conclusion differs; the run of fact 2; another head; a check with no job of its name; a named job that passed beside another that really failed. Control: passes at RED.
3. `the_check_must_have_waited_for_the_lost_job`: created in the second the lost job ended gives `Lost`, one second before gives `Other`. A job that passed and ended one second after the lost one gives `Other`, in the same second `Lost`. A check that failed beside a lost job created after its own end gives `Other`, whether or not the lost job is a named check; created in the second it ended, `Lost`. That carried job as the only named check, with nothing else failed, gives `Lost`. Fails at RED.
4. `a_run_with_no_conclusion_is_running`: with a lost job and its check; with no failed job yet. With a real failure beside them it is `Other` at once. A named job that ended `success` gives `Passed`, in an attempt that ended `success` and in one with no conclusion yet. One name that passed beside a lost one is `Passed`. Fails at RED.

In `crates/shipmaster-adapter-github/tests/gh_actions_run.rs` (new), with the harness of `gh_checks.rs`:

5. `an_attempt_is_the_run_then_its_jobs`: the exact two calls, with the attempt of the first answer in the second one, and the exact value; `runner_id` 0 and `null`; a runner with no steps; a job in progress; a job name that loses its escape character. The fake prints times with no milliseconds, as GitHub does. Fails at RED.
6. `an_answer_out_of_shape_is_an_error`: each `detail` above, 100 jobs given of 101, a time with milliseconds, not JSON, and exit 1. Fails at RED.

In `crates/shipmaster-core/tests/run_no_runner.rs` (new), with the fakes of `run_with_fixes.rs` and a fake of each GitHub port and of the clock:

7. `a_lost_runner_starts_no_session_and_counts_no_round`: the line and the refusal, with a CI cap of 1; no notice, no journal row, no log read. Fails at RED.
8. `a_run_that_has_not_ended_is_read_again`: ended on the second read, and on the third, gives the refusal of 7 after 1 and 2 sleeps. Not ended on the third refuses as Running, with 2 sleeps. The exact lines, in the order of Frozen interface. Fails at RED.
9. `a_run_that_cannot_be_read_opens_the_round`: the session starts as today, with no new line. Control: passes at RED.
10. `every_failed_check_must_be_a_lost_runner`: two runs, both lost: one refusal names both. Two failed names of one run: one read, and one entry in the line, the refusal and the command. One lost and the other `Running`, or `Passed`, then both lost: one sleep, one `has not ended` line only for `Running`, then one refusal that names both. One lost and one real: the round. A failed commit status beside a lost run: the round, and no run is read. Fails at RED.
11. `a_resumed_pr_with_a_lost_runner_refuses_the_same`: no `shipcraft pr`, no session, also with a refused fix row at this head. Fails at RED.
12. `a_resumed_pr_with_no_review_runs_shipcraft_pr`: in both CI modes, and without `with_actions_runs` too, it runs once, then the run waits for the merge. A pending review refuses as today with no `shipcraft pr`. A review still missing after it refuses as today, with one `shipcraft pr`. A suite check that really fails after it opens round 1, and so does `shipcraft/ci` without `suite_checks`. Fails at RED.
13. `a_resumed_pr_with_a_check_to_come_runs_shipcraft_pr`: the suite check missing, then pending, then `shipcraft/ci` pending, then missing: one `shipcraft pr`, no run read, no session, then the merge wait. Still missing after it: item 118's refusal, with one `shipcraft pr`. A failed check that is lost after it: the refusal of 7. Without `suite_checks`, a missing `shipcraft/ci` refuses as today. Fails at RED.
14. `a_rerun_that_ends_while_shipmaster_reads_is_not_a_failure`: fresh and resumed. `Running`, then every check `success`; `Running`, then no check; `Passed`, then `success`, after one sleep and with no `has not ended` line: each goes on with one more `shipcraft pr`, with no session, no fix row and no CI round. With the review approved already, a fresh run, whose `shipcraft pr` was refused, runs it once more, and a resumed one goes to the merge wait with none. A fresh run's second `shipcraft pr` that exits 0 with the review still missing gives today's `no shipcraft/review result`; one that refuses with the review approved gives its own refusal. A review pending after the new read gives Shipcraft's refusal, with no second `shipcraft pr`. After a fix, the run goes on once at the new head too. `Passed` three times opens the round. A resumed run whose one `shipcraft pr` was refused does not go on again after a new read: a check still missing refuses as in item 118, and a review missing or approved with that refusal of Shipcraft. Fails at RED.

In `crates/shipmaster-cli/tests/run_no_runner.rs` (new), with the harness of `run_github_ci.rs` and a `gh` that also answers the two calls above. Every run in this file has `run_attempt` 3, so that item 137 changes none of them:

15. `a_job_with_no_runner_stops_the_run`: the exact stdout and stderr, exit 1, one claude session, no fix row, no `--log-failed` and no `rerun` call. Fails at RED.
16. `a_run_cancelled_by_a_newer_push_opens_the_round`: the attempt of fact 3 gives the lines of today's round. Control: passes at RED.
17. `the_run_goes_on_after_the_job_ran`: after 15, the checks turn green and there is no review. A second `shipmaster run` calls `shipcraft pr` once, starts no session and ends at the merge. Fails at RED.

### Locked cases changed in place

None. The gate ran every one of them unchanged.

### Locked cases the change could affect

- `crates/shipmaster-cli/tests/run_github_ci.rs`, all 8: their `gh` exits 97 on the new read (fact 8), so they are controls of choice 5.
- `crates/shipmaster-core/tests/run_event_sites.rs` and `run_step_sites.rs`: neither new line starts as a typed line does.
- `crates/shipmaster-adapter-github/tests/gh_checks.rs`: `CheckRun::new` keeps its four arguments.

| Boundary | Cases |
|---|---|
| Lost, or a real failure beside it | 1, 2, 10, 16 |
| Created before or after the lost job ended; a lost job of an earlier attempt | 3 |
| Ended, not yet, or ended well meanwhile | 4, 8, 14 |
| A read that fails | 6, 9 |
| The cap and the rows | 7, 15 |
| Fresh, resumed | 11, 12, 13, 14, 17 |

## Limits and open points for later items (not tested here)

- L1: a check that runs even when a job it needs was cancelled, and that also runs tests of its own, reads as a lost runner when those tests fail, if it waited for that job in the same attempt. After the rerun the lost job has run, so the failure is then read as real.
- L2: an attempt with more than 100 jobs is an unreadable answer, and opens the round as today.
- L3: when a job that passed ends after the lost one, the judgement gives today's round (choice 4). It was not seen in the runs read.
- L4: a resume during a rerun waits in `shipcraft pr`, so it holds a runner slot, and for at most the project's `ci_timeout`. Past that it ends in item 118's `GitHub CI was not green` refusal, whose Next does not say to run shipmaster again. That text stands in a locked case (`run_github_ci.rs`), so a better one is a later item.
- L5: the check of a fork's PR was not looked at.
- L6: Shipcraft posts a `pending` review when one starts. If shipmaster is stopped during that review, the status stays, and each later run refuses until a person runs `shipcraft pr`, as the refusal's Next says. Its Why says `shipcraft pr exited 0`, which is not so on a resume. Shipmaster cannot tell a stopped review from one that still runs elsewhere, and a second one beside it would cost a review, so this stays as today.
- L7: a rerun of only `suite`, by hand, beside a lost job that was not rerun, opens today's round if it fails again (choice 4). The refusal's Next reruns every failed job.

## Expected size

17 cases, all new, 3 of them controls (2, 9 and 16). The cap is 24.

Product lines, measured from main to the gate's GREEN (the RED's stubs included) with `git diff --no-renames --numstat`, without tests and this file: 488 added and 25 removed (core 387 and 22, GitHub adapter 98 and 1, app 1 and 0, docs 2 and 2). The limit is 694 added (1,000 at 1.44x); at 1.44x, 488 is about 703. Tests: 2,834 lines in the four new files, 1,971 of them in the core's `run_no_runner.rs`, whose first 1,080 or so are copied helpers.
