# Item 137: Shipmaster asks GitHub to rerun a job that got no runner

Lane: behavior
Area: app, ci, fix, github, run
Branch: item/137-rerun-a-lost-job

This is a new behavior, with no line that names a release it fixes. The RED runs `shipcraft red` without `--fix`.

What changes: when item 136 finds that a suite check failed only because GitHub gave a job no runner, shipmaster runs `gh run rerun <run> --failed` itself, waits for the rerun, and goes on. It asks at most twice for one run. A third attempt with no runner stops with item 136's refusal, unchanged.

Order and release: item 136 is merged (91db7da). This is shipmaster's first own write to GitHub, and the owner approved it on 2026-12-15. The ADR amendment, `docs/adr/adr-009-amendment-ci-rerun.md`, is on main (8ca4275).

Status: draft by Claude, 2026-12-15; the owner approved its open decisions (a), (b) and (c) on the same day. Choices 9 to 11 came from the review of the gate after that. Each takes the safer side, as recommended, and the owner can still change them. The pre-RED gate passed on 2026-12-15, in a scratch clone at 6533471: at the RED 19 of the 20 cases fail and the control 10 passes; at the GREEN the whole workspace suite passes (1,592 cases), with no existing test file changed. Every size and every "Fails at RED" below is measured.
- choice 1: the count is GitHub's `run_attempt`. It needs no journal row, and a resume does not start it again. A rerun a person asked for counts too.
- choice 2: at most 2 reruns, so attempts 1 and 2 are rerun and attempt 3 is not. Of the 5 pull requests measured, one needed 1 rerun and four needed 2 (fact 1).
- choice 3: after its own request, shipmaster waits until the new attempt has a conclusion before it runs `shipcraft pr`. `shipcraft pr` could wait too, since GitHub shows no suite check while a rerun runs (fact 2). But it holds a runner slot all that time and shipmaster's wait holds none (fact 6), and its limit is the project's `ci_timeout`. It also stops at once on an old failed check, and whether GitHub still shows one in the first moments after the request was not measured.
- choice 4: the wait has a limit of 120 reads for each run, one poll apart, so about 60 minutes when GitHub answers fast. A lost job takes 15 minutes to end. It is a count and not a clock: L4 says when it is longer.
- choice 5: `--failed` and never the whole run. GitHub then repeats only the jobs that did not pass, on the same commit. No check is skipped.
- choice 6: the write is a port of its own. `Hosting`, `GithubChecks` and `ActionsRuns` still never write.
- choice 7: no flag and no setting. Without a lost runner the command never runs.
- choice 8: a rerun that this process did not ask for gets no long wait of its own. No failed check names its run then, so shipmaster has no run to read, and item 136 already goes on with `shipcraft pr`, which waits.
- choice 9: a rerun that shipmaster waited for and that ended `cancelled`, with the PR still open at the judged head, stops for a person. It starts no fix session, counts no CI round and sends no notice. A person most likely cancelled it, and nothing in the code is to be fixed. The other way is today's CI round, as item 136 does for any run that ended `cancelled`.
- choice 10: the PR is read again right before the first call, so that a run is rerun only while the PR is open at its head.
- choice 11: after the waits, the checkout must still be on the item's branch at the judged head. The wait can last an hour, and `shipcraft pr` pushes what is checked out.

Decided by the owner on 2026-12-15, each as recommended:
- (a) shipmaster may run `gh run rerun <run> --failed` by itself, within the bound of choice 2.
- (b) choice 2: 2 reruns. One would have saved one of the five pull requests measured.
- (c) choice 4: 60 minutes for each rerun, then a person. The count of reads that stands for it is this item's.

Sources: ADR-009 ("any call to an external system are typed actions of the orchestrator, outside the reach of worker sessions") and its amendment `adr-009-amendment-ci-rerun.md`; BDR-001, HR-2; `docs/specs/spec-04-cli.md`, "What shipmaster writes"; items 009, 020, 055, 096, 118 and 136.

## Discovery card

- Problem:
  - A job with no runner stops a run that has nothing wrong in it, and a person must see it, rerun the job and start shipmaster again. GitHub gave the job no runner on five pull requests in two days.
- Success signal:
  - A run whose macOS job got no runner once or twice reaches the review and the merge wait with no person and no fix session.
  - The log says which run was rerun, which rerun it was, and how it ended.
  - No real failure is ever rerun, and no run is asked for a third rerun.
- Out of this item:
  - a rerun of a flaky test; a rerun on a red `shipcraft/ci`;
  - a setting per project (L2).
- Process:
  - Before the RED: nothing. The ADR amendment is on main already.
  - Pre-RED gate in a scratch clone (done): the sizes, each "Fails at RED", and one full run of the GREEN state.
  - RED stubs: `rerun_failed` gives `Failed` with `what` `gh run rerun` and `detail` `not implemented`; `with_actions_rerun` keeps nothing, and takes `self` and `_rerun`, since clippy refuses a `mut self` that nothing changes. The GREEN adds `mut`, which changes nothing for callers.
  - The GREEN makes one commit and stops above 694 added product lines.

## Measured for this item

Run facts were read from GitHub's public API on 2026-12-15, code facts at 91db7da; the code is the same at 6533471.

1. Attempts until the macOS job got a runner: run 49394670478 (PR 168) 3, 49584178998 (PR 171) 3, 49604116046 (PR 175) 3, 49632767144 (PR 178) 2, 49648479539 (PR 180) 3; this last attempt had its runner, and ended `success` (item 136, fact 10).
2. In run 49584178998, attempt 2 started at 16:19:20 and its `suite` job was created at 16:34:26, when `test-macos` ended. In attempt 3 the macOS job waited 5 min 24 s for its runner, and passed. While a rerun runs, GitHub gives no `suite` check run with `filter=latest`, the filter that shipmaster and Shipcraft use (item 136, fact 11).
3. The program's calls to gh are all reads today: `pr view`, `api` and `run view` (`crates/shipmaster-adapter-github/src/lib.rs:174`, `:331`, `:362`, `:498`, `:510`, `:607`, `:626`). The file's header says it never writes.
4. `gh run rerun [<run-id>] --failed` is documented as "Rerun only failed jobs, including dependencies" (gh 2.102.0). What it prints and its exit code on a run that cannot be rerun were not observed. The scope a token needs is not verified.
5. The merge wait stops after 5 failed reads in a row (`FAILED_READS`, `crates/shipmaster-core/src/pr.rs:1456`).
6. After `shipcraft pr` ended, the run holds its item lock and its worktree but no session or runner slot: the slots are held only around a session and around `shipcraft pr`.

## Behavior

### `shipmaster-core`

When item 136's judgement gives `Lost` for every failed check, and item 136 would refuse:

1. If any of those runs is at attempt 3 or later, refuse as item 136 does. No run is rerun.
2. Print item 136's `no runner at` line. Then read the branch's PR again, and apply step 4's rules to it: a PR that is not open at the judged head ends the item, waits or refuses there, and no run is rerun. Then, for each run in order, call the rerun, and print its `asked GitHub` line once GitHub took it. A call that fails prints no line and refuses, and the runs after it are not asked.
3. For each run in order, read it until its attempt is higher than the one that was judged and has a conclusion. The first read comes at once, and one `poll` passes between two reads of one run. Then print its `ended` line. Each run has its own two counts:
   - Reads, at most 120, the failed ones included. After read 120 with no conclusion, refuse.
   - Failed reads in a row. The fifth refuses, also when it is read 120. Each one before it prints one line, unless it was read 120. A missing `gh` refuses at once.
4. Read the branch's PR again, as a resume does, and print nothing yet. One merged at the judged head ends the item, or goes to the merge wait while GitHub gives no merge commit. One that is closed, at another head or merged at another commit gives the refusal of a resumed PR (`PR #<n> for <branch> is closed, not open`, `… is merged, not open`, `PR #<n> head <x> is not HEAD <h> of <branch>`). A read that fails, or finds no PR, refuses as after `shipcraft pr` (no case). For a PR still open at the judged head, two checks follow, in this order:
   1. A rerun that ended `cancelled` refuses, also beside one that ended otherwise.
   2. The checkout is read: the current branch and HEAD. When the branch is not the item's, or HEAD is not the judged head, refuse. So neither `shipcraft pr` nor a fix session starts on another commit.
5. If every rerun ended `success`, run `shipcraft pr` again and go on as after a fix. Any other conclusion (`failure`, `timed_out`) judges the PR as on a resume (item 136), which runs `shipcraft pr` only when no check failed. A real failure opens the fix round as today. A lost runner comes back to step 1.

Item 136's rules hold here, with two points made exact:
- It goes on with `shipcraft pr` once for a head. A rerun that ended starts that count again. The bound is step 1's.
- In a fresh run the judgement of step 5 still knows that this run's last `shipcraft pr` refused. So with the checks green and the review approved, `shipcraft pr` runs again, as in item 136. On a resume whose run had none, it goes to the merge wait.

GitHub's attempts only go up. Shipmaster keeps, for the whole process, the highest attempt it read of each run. A read that gives a lower one counts as that highest attempt with no conclusion yet, in the wait and in the judgement. So the wait reads again, and item 136's judgement reads again up to its 3 reads and then refuses with `has not ended`. An old answer never asks for a rerun.

Each `shipcraft pr` that refuses is quoted where item 136 quotes it, so before the `no runner at` line, and at most once: a judgement after a rerun quotes nothing again.

No step counts a CI round or sends a notice. Only an item that ends as merged gets its `merged` row, written where every merged item's is. A resumed PR goes through the same steps. A signal during the wait gives the refusal of a run interrupted after its PR was read (`interrupted_pr_refusal`, `pr.rs`), unchanged; the rerun goes on at GitHub. This follows from the code and has no case.

### `shipmaster-adapter-github`

`rerun_failed` judges the exit code only, never the output. The file's header names this one command as its only write.

### `shipmaster-app`

`run_item` adds `.with_actions_rerun(&gh)`.

### Docs (the GREEN's edits)

- `docs/specs/spec-04-cli.md`, "What shipmaster writes", the "On the remote" bullet becomes:

  > On the remote: the push of the item branch and the PR, through `shipcraft pr` (item 009); and `gh run rerun <run> --failed` on an Actions run of that PR's head whose failed jobs got no runner, at most twice for one run (item 137).

- `docs/specs/spec-06-environment-contract.md`, point 3, the "On the remote" bullet becomes:

  > On the remote: the push of the item branch, the PR that `shipcraft pr` opens and updates, and the rerun of an Actions run's failed jobs that spec-04 bounds (item 137).

- `docs/adr/adr-009-amendment-ci-rerun.md`, the line `Implementation at main`: implemented by item 137.
- The header of `crates/shipmaster-adapter-github/src/lib.rs`, which says that the adapter only reads.
- `README.md`, after item 136's sentence: shipmaster reruns those jobs, at most twice (item 137).

## Frozen interface

```rust
// shipmaster_core
/// Port: the one write to GitHub shipmaster makes itself (ADR-009's amendment, item 137).
/// Never gains a required method.
pub trait ActionsRerun {
    /// `gh run rerun <run> --failed`. `Ok` says only that GitHub took the request.
    fn rerun_failed(&self, run: u64) -> Result<(), ToolError>;
}
impl<'a> FixPorts<'a> { pub fn with_actions_rerun(mut self, rerun: &'a dyn ActionsRerun) -> FixPorts<'a>; }

// shipmaster_adapter_github
impl ActionsRerun for GhCli { /* … */ }
```

The call's arguments are exactly `run`, `rerun`, `<run>`, `--failed`. A failed exit is `ToolError::Failed` with `what` `gh run rerun` and the adapter's usual `exit <n>: <last line>`. Without item 136's `with_actions_runs`, item 136's behavior stays. Without `with_actions_rerun` nothing is rerun: step 2 still reads the PR once more, and one still open at the judged head gets item 136's refusal. The program always gives both.

New lines on stdout, where `<k>` is the attempt that was judged:

```text
shipmaster: asked GitHub for rerun <k> of 2: gh run rerun <run> --failed
shipmaster: rerun <k> of 2 ended <conclusion>: run <run>, attempt <n>
shipmaster: <what> failed: <detail>; reading again in <poll> s
```

`<conclusion>`, `<what>` and `<detail>` are printed through `safe`, as every text from a port is.

Example, for a job that gets its runner on the third attempt:

```text
shipmaster: no runner at <h>: test-macos (run 4242, attempt 1); no fix session and no CI round
shipmaster: asked GitHub for rerun 1 of 2: gh run rerun 4242 --failed
shipmaster: rerun 1 of 2 ended failure: run 4242, attempt 2
shipmaster: pr #13 <url> at <h>
shipmaster: no runner at <h>: test-macos (run 4242, attempt 2); no fix session and no CI round
shipmaster: asked GitHub for rerun 2 of 2: gh run rerun 4242 --failed
shipmaster: rerun 2 of 2 ended success: run 4242, attempt 3
shipmaster: shipcraft pr started: <title>
```

Refusals, exit 1. `<next>` is item 136's Next for `Lost`, with the runs of this judgement:

| When | Line 1, after `shipmaster refused: ` | Why | Next |
|---|---|---|---|
| Attempt 3 or later | item 136's, unchanged | item 136's, unchanged | `<next>` |
| The call failed | `gh run rerun failed` | the error's detail | `check that gh's token may rerun workflows (if not, rerun the failed jobs on the run's page on GitHub instead), then <next>` |
| The call passed its deadline | `gh run rerun failed` | the error's detail | `<next>` |
| 5 failed reads in a row | `<what> failed 5 times in a row while shipmaster waited for a rerun` | the error's detail | `wait until the run ends (gh run watch <run>), then run shipmaster run again` |
| 120 reads | `rerun <k> of 2 of Actions run <run> has not ended on PR #<n>` | `shipmaster read it 120 times, <poll> s apart, and GitHub gives it no conclusion yet; it started no fix session and counted no CI round` | as the row above |
| A rerun ended `cancelled` | `rerun <k> of 2 of Actions run <run> was cancelled on PR #<n>` (the first one cancelled) | `the rerun ended cancelled and the PR is still open at <h>, so it says nothing about the code; shipmaster started no fix session and counted no CI round` | `<next>`, with the cancelled runs only |
| The checkout moved | `the checkout moved while shipmaster waited for a rerun: <current branch> at <HEAD>` | `shipmaster goes on only on <branch> at <h>, the commit whose CI it judged` | `put this checkout back on <branch> at <h> (keep anything else on another branch), then run shipmaster run again` |

A missing `gh` keeps its existing text, with the Next of its step: `<next>` for the call, and the `gh run watch` one for a read. A git read that fails in step 4 keeps its existing text too, with the Next of the moved checkout (no case). Which scope the token needs is not verified (fact 4). A deadline keeps the code `command_deadline`, on the call and on the fifth failed read. Item 136's `Lost` Why is also used at attempt 3: the log's lines above it say what was rerun.

Unchanged: every flag, every JSON document and golden file, every journal row, and everything shipmaster does on a real failure.

## Acceptance criteria (countable)

In `crates/shipmaster-core/tests/run_rerun.rs` (new), with the fakes of item 136's `run_no_runner.rs` and a fake `ActionsRerun`:

1. `a_lost_runner_is_rerun_and_the_run_goes_on`: attempt 1, the rerun ends `success`: the lines, one call, a second `shipcraft pr`, the merge wait, no row and no session, with a CI cap of 1. Fails at RED.
2. `the_second_rerun_is_the_last`: attempts 1 and 2 lost and 3 `success` goes on after 2 calls, with the lines of the example. With 3 lost too, item 136's refusal after 2 calls. Fails at RED.
3. `the_bound_counts_githubs_attempts`: a resumed PR at attempt 2 asks once; at attempt 3 and at 5 never. Fails at RED.
4. `a_rerun_that_fails_for_real_opens_the_round`: attempt 2 has a failed test: one fix session, round 1 of the cap, no second rerun; with a CI cap of 1, the cap's refusal. Fails at RED.
5. `nothing_goes_on_before_the_rerun_ends`: the reads give the old attempt, then the new one with no conclusion, then `success`: 2 sleeps, and `shipcraft pr` comes after the last read. The PR is read right before the call. An attempt two higher, which a person asked for, is taken too. Fails at RED.
6. `the_wait_has_a_limit`: ended on read 120 goes on; not ended on read 120 refuses, after 119 sleeps. When read 120 is also the fifth failed one in a row, the refusal of the failed reads. Two runs that each end on read 101 go on: the limit is per run. Fails at RED.
7. `failed_reads_stop_the_wait_at_five`: 4 in a row, a good one, and 4 more go on; 5 in a row refuse. Reads past their deadline count too, and a missing `gh` refuses at once. Fails at RED.
8. `a_call_that_fails_is_not_repeated`: one call, the refusal, no read after it, also past its deadline and with no `gh`; with two runs, the second is not asked when the first call fails, and no run is read when the second one does. The Next names the token only for a call that failed. Fails at RED.
9. `two_lost_runs_are_each_rerun_once`: in order, and `shipcraft pr` after both ended. One that ended `success` beside one lost a third time, in either order: item 136's refusal, with no second `shipcraft pr`. With one at attempt 1 and one at attempt 3, no call at all. Fails at RED.
10. `nothing_else_is_ever_rerun`: no call for a real failure beside a lost job, a run cancelled by a newer push, a run that has not ended, a run that cannot be read, a failed commit status, and a red `shipcraft/ci`. Control: passes at RED.
11. `a_pr_that_changed_meanwhile_is_not_rerun_again`: after a rerun that ended `failure`, and after one that ended `success`: the PR is closed, at another head, or merged at another commit: the refusal of step 4. Merged at the judged head: the item ends, with no refusal; with no merge commit yet, through the merge wait. Each makes one `rerun` call and no second `shipcraft pr`. Fails at RED.
12. `a_rerun_already_under_way_is_not_asked_again`: a resume at attempt 2, asked by a stopped run or by a person, with no suite check. `shipcraft pr` runs once with no `rerun` call before it. When it passes, the merge wait, with no call. When it is refused and attempt 2 is lost, one quote, one call, as rerun 2 of 2, and a second `shipcraft pr` after it. Fails at RED.
13. `a_rerun_that_ended_red_is_judged_as_on_a_resume`: attempt 2 ends `failure`, and the suite check is green. With the review approved, a fresh run whose `shipcraft pr` was refused runs it again, and a resumed one goes to the merge wait with none. With no suite check, `shipcraft pr` runs once more; when it is refused and attempt 2 is lost, rerun 2 of 2; attempt 3 lost too ends in item 136's refusal, after 2 calls, with each `shipcraft pr` quoted once. An attempt 2 that ended `timed_out` is judged the same way, and its line has no control character. On a resume with no suite check, `shipcraft pr` is refused and attempt 1 is lost; its rerun ends `failure`, or `success`, and there is again no suite check in the end: `shipcraft pr` runs once more than without the rerun, and the run reaches the merge wait after 1 call. Fails at RED.
14. `a_pr_that_changed_before_the_call_is_not_rerun`: the run had not ended at the first read, and the PR changes during the sleep, in the five ways of case 11: the same ends, with no call and no `asked GitHub` line. Fails at RED.
15. `a_cancelled_rerun_stops_for_a_person`: the first rerun or the second ends `cancelled`: the refusal, with a CI cap of 1, no session, no row, no notice and no second `shipcraft pr`. With the PR changed in the five ways of case 11, that case's ends. Beside a run that ended `success`, only the cancelled one is named. Fails at RED.
16. `a_checkout_that_moved_stops_the_run`: another branch, another HEAD, or both, after a rerun that ended `success`, in a real failure or lost again: the refusal, with no second `shipcraft pr`, no session and no second call. A PR merged at the judged head still ends the item. Fails at RED.
17. `an_older_attempt_is_read_again_and_never_rerun`: after attempt 2 was read, attempt 1 twice more and then attempt 2: 2 calls, as rerun 1 and rerun 2. Attempt 1 three times more: the `has not ended` refusal after 1 call. In the wait, attempt 3 running and then attempt 2 ended: the wait goes on until attempt 3 ends. Fails at RED.

In `crates/shipmaster-adapter-github/tests/gh_rerun.rs` (new), with the harness of `gh_checks.rs`:

18. `rerun_failed_runs_one_command`: the exact arguments, and any output with exit 0 is `Ok`. Fails at RED.
19. `a_refused_rerun_is_an_error`: exit 1 with a message, and a missing program. Fails at RED.

In `crates/shipmaster-cli/tests/run_rerun.rs` (new), with the harness of item 136's `run_no_runner.rs`:

20. `a_lost_runner_is_rerun_from_end_to_end`: the fake `gh` takes `run rerun 4242 --failed`, and from then on gives `run_attempt` 2 and `success`. The exact stdout, exit 0, one claude session. Since the first read comes at once, the case does not wait. Fails at RED.

### Locked cases changed in place

None. Item 136's core cases build their ports without `with_actions_rerun`, and its CLI cases run at attempt 3.

### Locked cases the change could affect

- Item 136's `run_no_runner.rs` in the CLI's tests: a control of the bound, since it allows no `rerun` call.
- `crates/shipmaster-cli/tests/run_github_ci.rs`: its `gh` exits 97 on item 136's read, so nothing is rerun.
- `run_event_sites.rs` and `run_step_sites.rs` (core): no new line starts as a typed line does.

| Boundary | Cases |
|---|---|
| Attempts 1, 2, 3 and more | 1, 2, 3, 9 |
| Never on another failure | 4, 10 |
| Waiting: not yet, the limit, failed reads | 5, 6, 7 |
| The call fails | 8, 19 |
| The PR changed, before the call or after the rerun | 11, 14, 15 |
| A rerun that was cancelled | 15 |
| The checkout changed | 16 |
| GitHub answers with an older attempt | 17 |
| A rerun that another process asked for | 12 |
| What goes on after a rerun | 1, 4, 13 |

## Limits and open points for later items (not tested here)

- L1: item 136's L1 applies: a check that also runs tests of its own could be rerun, at most twice.
- L2: every project in recheck mode gets the rerun. A setting per project is left until one needs it.
- L3: a rerun costs the project's Actions minutes, for the jobs that did not pass.
- L4: a run that waits here keeps its place in the work in progress, up to about two hours with two reruns of one run. The limit is 120 reads for each run, and the runs of one judgement are asked for together and waited for one after the other: with two lost runs, the second can be waited for about two hours after its request. Each read is two `gh` calls with a deadline of 5 minutes each, so slow answers make it longer too. The amendment's "up to 60 minutes for each rerun" is this count with fast answers.
- L5: a run stopped between the request and its end leaves the rerun going at GitHub. The next `shipmaster run` finds no suite check and waits in `shipcraft pr` (item 136), as it does when a person asked for the rerun first. That wait ends at the project's `ci_timeout`, with item 118's `suite missing` refusal. Two reruns that ended `success` were timed: 13 and 18 minutes.
- L6: when `suite_checks` names the lost job itself and another job of the run still runs a minute later, item 136 refuses with "has not ended", and nothing is rerun until the next `shipmaster run`.
- L7: a refused call can leave a rerun going: the first of two runs when the second call fails, or a call past its deadline that GitHub took. The Next still names every run, and what gh answers for a run that is already going was not observed (fact 4).
- L8: when step 2 or step 4 finds no PR on a resume, the refusal's Why says `shipcraft pr exited 0`, and that command did not run.
- L9: the memory of the highest attempt lives in one process. If a run stops right after its request and GitHub still shows the old attempt to the next `shipmaster run`, that one asks again, and prints the same `rerun <k> of 2`. What GitHub shows in those moments, and what it answers to the second request, were not observed. "At most twice for one run" holds within a process, and across processes once GitHub shows the new attempt.
- L10: after the refusal of a cancelled rerun, a `shipmaster run` started with no new rerun finds the red check of a run that ended `cancelled`. Item 136 gives that a CI round, and its locked case 16 keeps it so. The Next asks for the rerun first.
- L11: the checkout is read once, right after the waits. A person who changes it during the judgement that follows, or during `shipcraft pr`, is not seen, as today. The PR can change in the same way in the moment between its read and the call.

## Expected size

20 cases, all new, 1 of them a control (10). The cap is 24.

Product lines, measured from main at 6533471 to the gate's GREEN, the RED's stubs included, with `git diff --no-renames --numstat`, without tests and this file: 419 added and 111 removed (core 399 and 105, GitHub adapter 15 and 2, app 1 and 0, docs 4 and 4). The limit is 694 added (1,000 at 1.44x); at 1.44x, 419 is about 603. Tests: 2,900 lines in the three new files, 2,460 of them in the core's `run_rerun.rs`, whose first 1,089 are copied helpers.
