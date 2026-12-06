# Item 015: `orq run` sends a CI failure or a Blocking review back to a fix session, up to a round cap (0.1 Pilot)

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes). Victor delegated the delivery of the 0.1 items (2026-12-06), so the orchestrating session takes the choices a review flags as the owner's, and the PR lists them:
- choice 1: a Blocking review gets a GREEN-role fix session with no new RED. That session may only make the existing tests pass or change code no test or rule pins down. A finding that needs a behavior change or a test ends in "changed nothing" and goes to a person. Every review round in this repository so far took a new RED and GREEN (fact 7), and item 009's Next lines say "a new RED, then a GREEN".
- choice 4: a `shipcraft/ci` `error` opens a CI round only when Shipcraft's own run record at that head is a red suite with failing cases. The state that a red suite publishes was never measured (fact 10).
- choice 5: the CI log goes to the session by its path, not by its bytes.
- choices 5 and 8 read Shipcraft's private run record (`runs.jsonl`) and re-implement its test-glob matching. This departs from ADR-003's "talks to Shipcraft only through its command line" and from item 006 choice 13, as item 009 choice 6 did. The PR names this reading of ADR-003.
- choice 6: the review comment is trusted only when this account posted it. It goes into the agent's argument list, which any local user can read with `ps`, unlike the CI log.
- choice 8: a fix never changes a test file, `.shipcraft.toml`, `.shipcraft/`, or a file that `test_command` or `check` names, on either lane.
- choice 11: the caps are the constants 2 and 2. The roadmap's "configurable" waits.
- choice 12: fix rows use a new phase value, `fix`. No released orq reads the journal (0.1.0 has none). The unreleased orq of items 012 to 014 skips those rows with its notice.
- choice 13: orq refuses a second fix session at a head where a fix attempt already ended `refused` or `failed`.
- choice 15: the locked binary case `review_changes_requested_quote_shipcraft_and_stop_before_wait` changes in place.

From the spec "item pipeline (0.1)" (spec-01: "A CI failure or a Blocking finding returns the item to a fix session with the log or the notes. Past the round cap, the item becomes waiting for a person"), the spec "context pack (0.1)" (spec-03: "A fix session receives what GREEN received plus the failing log or the Blocking notes"), the spec "command line (0.1)", the roadmap's idea "Reactions to PR, CI and review with a round cap", ADR-003, ADR-004, ADR-007 and ADR-009, items 002, 007, 009, 010, 012 and 013, and item 009's and item 013's Limits. Items 001 to 014 are on main (f37c4b7). This item branches from there.

Today the PR stage stops at the first CI failure or review with Blocking findings. `orq run` exits 1 with item 009's three lines, whose Next line ends `orq run does not run fix rounds yet` or `orq run does not run review rounds yet`. Item 002's state machine already counts the rounds and moves an item to `Fix` or, at the cap, to `Waiting`. Nothing acts on `Fix` yet. This item makes `orq run` act on it:
- From `Fix`, orq starts a fix session with the GREEN role and gives it the CI evidence or the Blocking review.
- The session commits on the branch.
- orq checks the commits as facts, runs `shipcraft pr` again, and reads the new head's statuses.
- At the cap the item is `Waiting`, and orq stops with exit 1 and three lines that name the reason and the evidence.

## Discovery card

- Problem: in four of the six item PRs the first review requested changes (item 009 fact 5). Each time, a person read the review, started a round and ran `shipcraft pr` again. A CI failure after the GREEN needs the same. orq stops at the first one, so a run rarely ends in a merge without a person.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex`, `claude` and `gh`, `orq run <project> 002` does this:
  - Its first `shipcraft pr` gets a review with one Blocking finding. orq prints `orq: review requested changes at <g1>: on this machine: CHANGES REQUESTED, Blocking 1 (codex) (round 1 of 2)`.
  - It starts `orq: fix started: claude (review round 1 of 2) at <g1>` and gives the fake claude the review comment.
  - It sees one fix commit on the branch that changes no protected file.
  - It runs `shipcraft pr` again and reads `review approved` at the fix commit.
  - It waits for the merge and exits 0.

  The journal holds a `fix` attempt with its reason, the judged head and the fix commit. With CI failing twice in a row, the run stops after one fix session with exit 1 and the cap's three lines.
- Out of this item:
  - a review round that starts a new RED (choice 1; a later item);
  - caps set by the user (choice 11);
  - the timer for a PR with no activity;
  - resume after a fix commit whose journal row is missing (Limits);
  - stopping a leftover `shipcraft pr`;
  - CI on GitHub (`[execution] ci = "github"`);
  - `orq status`, `pending`, `answer`, `report` and `doctor`;
  - streaming `shipcraft pr`'s output.
- Process for this item's own RED:
  - As in items 006 to 013, the Codex RED sandbox denies writes under `.git` and denies `/bin/ps`, and may deny the network.
  - The RED session writes the tests, fixtures and stubs and stops.
  - `orq-adapter-shipcraft` gains `serde_json = "1"`, which `Cargo.lock` already has through three adapters. So `Cargo.lock` gains one dependency line and is part of the RED commit (CI runs `--locked`).
  - Before the RED starts, the orchestrating session captures the live fixture `pr-comments-14.json` (see "Samples the fakes replay"). The RED cannot do it: its sandbox may deny the network, and the sample depends on the account gh runs as.
  - The session the user talks to runs `shipcraft red` and the commit outside the sandbox, as AGENTS.md's handover steps say.

## Measured for this item

Checked on 2026-12-06 on macOS (Darwin 27.2.0) with shipcraft 2.97.0, git 2.54.0 and gh:
- in throwaway repositories with no remote under the session's scratch folder, deleted afterwards. Each was made with `git init -b main` and `shipcraft init --lang other --command 'sh run-tests.sh {junit}' --glob <glob>`, with a shell runner that writes one JUnit case per test script;
- GitHub was only read (`gh pr view <n> --json comments` on merged PRs).

Nothing ran in the real checkout, and no real agent ran.

1. No fix brief exists.
   - `.shipcraft/briefs/` holds `red.md` and `green.md` only. The strings of the Shipcraft 2.97.0 binary name only `briefs/red.md` and `briefs/green.md`.
   - `green.md` says "Start from the RED commit.", "Never edit a locked file or a lock" and "If a test looks wrong, stop and report the test with the reason".
2. `shipcraft pr` prints no findings.
   - Item 004's sample `shipcraft-pr-changes-requested.txt` ends with `shipcraft: shipcraft/review failure: on this machine: CHANGES REQUESTED, Blocking 1 (codex)` and Shipcraft's three-line refusal. It holds no line of the review itself.
   - `.git/shipcraft/output/` holds `ci.log`, `hook.log` and `red.log`, and no review file.
3. The findings are in the PR comment.
   - In PRs 1, 8, 10, 11, 13 and 14, all 16 review comments start with the same four lines:
     - `**shipcraft: review executed by codex, on this machine**`;
     - an empty line;
     - `CHANGES REQUESTED at <full head>` or `APPROVE at <full head>`;
     - `Blocking: N`.
   - Measurement comments (`**shipcraft: measurements for branch …**`) sit between them.
   - The rest varies. Blocking findings are headed `### Blocking 1: …`, `## Blocking 1: …` or `**1. …**`. Notes are headed `### Notes`, `## Notes`, `### Notes (non-blocking)` or `**Notes**`.
   - The 13 review comments of PRs 1, 8, 10, 11 and 14 are 2,134 to 7,035 characters long. PR 13's three are 4,369, 4,423 and 2,043 characters long.
   - `gh pr view 14 --json comments` printed one JSON object of 9,460 bytes, sha256 `1eb48b62ec422a370f125e677934ff9db095562a463d731570d9d1e3d007e841`. The same bytes came back on two reads.
   - Its `comments` array holds four comments. Each has `author.login`, `authorAssociation` (`OWNER`), `body`, `createdAt`, `id`, `includesCreatedEdit`, `isMinimized`, `minimizedReason`, `reactionGroups`, `url` and `viewerDidAuthor`.
   - `viewerDidAuthor` is `true` on all four: Shipcraft posts with the account gh runs as.
   - The bodies are a review of 4,226 bytes with `CHANGES REQUESTED at 75c47c9c3e5d5b2a5c73c5b8edf799d552dfd416`, a measurement comment, a review of 2,312 bytes with `APPROVE at da3d2611c1527d067233ffc7147cd6f229419e5c`, and a measurement comment.
4. `shipcraft report --findings --json` is not a reader of the open PR's review.
   - In a throwaway clone of this repository with no remote and this checkout's `runs.jsonl` copied in, it printed `{"kind":"findings_not_read","reason":"gh failed"}` and exited 0.
   - The binary's strings show it lists PRs with `--state merged` and groups their findings by classes. It is a report over merged PRs.
5. A CI failure.
   - On a branch whose one commit made a test fail, `shipcraft ci --base main` exited 1.
   - stdout: `shipcraft: 1 commit(s) checked in <base>..HEAD`.
   - stderr, in order:
     - the suite's output, cut: `shipcraft: output cut: the command wrote 4425 bytes; shown: the first 4096 and the last 22 line(s); all of it: .git/shipcraft/output/ci.log (SHIPCRAFT_OUTPUT=full prints everything)`;
     - `shipcraft refused: the suite fails at HEAD and there is no open cycle`;
     - `Why: outside an open cycle the suite stays green; a new failing test starts with RED`;
     - ``Next: fix the code, or open the new test cycle with `shipcraft red` ``.
   - `.git/shipcraft/output/ci.log` held the whole suite output (302 lines) and no commit id.
   - `.git/shipcraft/runs.jsonl` gained one line: `{"at":…,"branch":"item/x","code":"suite-red","commit":"<full HEAD>","docs_only":false,"failed":["t::a"],"failed_count":1,"layer":"ci","lock":"","reason":"the suite fails at HEAD and there is no open cycle","result":"refused","secs":0.244,"suite_in_checks":false}`.
   - A passing run writes `"result":"passed"` and `"code":""`. This checkout's row 205 of 208 is item 014's, written by its `shipcraft pr`: a `ci` row `passed` at commit `8d4ee90c…`. `.git/shipcraft/output/ci.log`'s mtime (15:17:27) is that row's `at`. So the CI that `shipcraft pr` runs writes the same two files at HEAD.
   - A line the failing test printed, holding a made-up `SECRET_TOKEN=abc123`, was in `ci.log` verbatim.
6. A CI run that is not a red suite.
   - Measured: a runner that exits 3 without writing JUnit made `shipcraft ci --base main` exit 1. It wrote `ci.log` and the row `{…,"code":"no-report","layer":"ci",…,"reason":"suite . did not write the JUnit report: `sh run-tests.sh {junit}` exited with 3 without writing to stderr","result":"refused",…}`, with no `failed` key.
   - Not measured: the binary's strings also hold the codes `ci-timed-out`, `lock-not-closed` and `ci-refused`.
7. This checkout's `runs.jsonl` (208 rows, read).
   - No CI row ever failed.
   - Nine review rows have `"result":"refused","code":"changes-requested"`.
   - Eight of them are on item branches: `item/003` twice, `item/005`, `item/006` twice, `item/008` twice and `item/009`. On each branch a new lock follows before the next review: a `red` row, or the `close` of a lock the branch had not closed before. So every review round of a behavior item was a new RED and GREEN.
   - The ninth, `chore/scaffold`, had no lock.
   - No row holds a finding's text.
   - Every row carries `branch` and `commit` keys.
8. In a linked worktree, `shipcraft ci` wrote `ci.log` to `<the worktree's git dir>/shipcraft/output/ci.log` and its row to `<the common dir>/shipcraft/runs.jsonl`, which every worktree shares.
9. After the lock closed, Shipcraft stops nothing.
   - After `chore(shipcraft): close lock d7e90857ebac`, three commits each printed `shipcraft: no open lock; commit allowed.` and exited 0:
     - one changed a passing control test;
     - one changed the test that failed at the RED (both tests are listed by the closed lock);
     - one added an `[orq]` table to `.shipcraft.toml`.
   - Then `shipcraft ci --base main` printed `shipcraft: 6 commit(s) checked in …` and `shipcraft: CI ok.`, and exited 0.
   - A commit that changed only product code, and a commit that added new behavior with no test, were also allowed, and CI passed.
   - So once the lock is closed, nothing in Shipcraft stops a commit that edits a locked test or changes behavior without a test.
   - Also measured: one more commit changed only the runner `run-tests.sh` so that it reports every case as passed. `shipcraft ci` then printed `CI ok.` with a failing test unchanged.
10. Test globs.
    - With `test_globs = ["crates/*/tests/**"]`, `shipcraft red` wrote a lock whose `files` were exactly `.shipcraft.toml`, `crates/a/tests/.hidden`, `crates/a/tests/new.sh`, `crates/a/tests/ok.sh` and `crates/a/tests/sub/y.txt`. Untracked files were included.
    - It did not list `crates/a/b/tests/z.sh`, `crates/tests/w.sh` or `crates/a/testsx/v.sh`.
    - So `*` matches one whole path segment, and `**` any number of segments, dot files included.
    - Every lock in this checkout lists `.shipcraft.toml` and the test files of its time (3 to 134 files).
    - This checkout's `test_command` is `scripts/test-junit.sh {junit}`, which no glob covers.
11. Not measured: which state `shipcraft pr` publishes for a red suite.
    - `shipcraft pr` needs a remote.
    - The binary's strings hold `on this machine: shipcraft ci failed (exit code …` and `on this machine: CI refused (shipcraft pr output says why)` (item 009 fact 8). Item 010 fact 9 left the same question open.
    - Item 009's table pairs `failure` with a failing suite and `error` with no verdict. Neither pairing was observed.
12. With an `[orq]` table at the end of `.shipcraft.toml`, `shipcraft status` exited 0 and printed no notice. With a lock open, a commit of that change is refused (item 013 fact 5), and every lock hashes `.shipcraft.toml` (fact 10).
13. Read at f37c4b7: `AgentCli` passes the prompt as the session's last argument (`crates/orq-adapter-agent/src/lib.rs`), so any local user can read it with `ps`. `getconf ARG_MAX` printed 1048576.
14. Read at f37c4b7: the state machine (`crates/orq-core/src/lib.rs`).
    - `Report::Ci` with `passed: false` adds 1 to `ci_failures`, and a pass sets it to 0.
    - `Report::Review` with `approved: false` adds 1 to `review`. An approval does not reset it.
    - A count that reaches its cap gives `Waiting`, else `Fix`.
    - `Report::Head` with a new head moves `Pr`, `Fix`, `Ci`, `Review` or `Merge` to `Ci`. The same head is ignored, and `Report::Head` does not move `Waiting`.
    - `Ci` and `Review` reports are ignored outside their states.
    - The locked cases `second_consecutive_ci_failure_reaches_waiting`, `second_blocking_review_reaches_waiting`, `stale_ci_failure_does_not_consume_cap` and `zero_ci_cap_waits_on_first_failure` (`crates/orq-core/tests/item_rounds.rs`) assert it.
    - Every caller builds `Item::tracked(<lane>, Caps { ci: 2, review: 2 })`.
15. Read at f37c4b7: the locked tests that build a failing CI or review status.
    - `crates/orq-core/tests/run_pr.rs`, through `run_pr`:
      - `ci_failure_and_error_stop_and_quote_shipcraft_only_when_needed` (item 009 AC 2);
      - `review_failure_opens_manual_round_but_error_retries_shipcraft` (AC 3);
      - `missing_pending_refused_and_duplicate_statuses_follow_table`, whose `shipcraft/ci` `Failure` is a stale duplicate status.
    - `crates/orq-core/tests/run_item.rs`, through `run_item`:
      - `behavior_lane_matches_run_pr_calls_progress_results_and_refusals` (item 010 AC 8, sub-case 2, a review failure);
      - `mechanical_pr_stage_keeps_review_ci_tool_and_closed_pr_refusals` (AC 9, sub-cases 0 and 2).
    - `crates/orq-cli/tests/run_pr.rs`, through the `orq` binary: `review_changes_requested_quote_shipcraft_and_stop_before_wait` (item 009 AC 19). It asserts exit 1, the stderr `… orq run does not run review rounds yet`, `gh.views` equal to `view\n`, and that no `gh.calls` line is exactly `13`.
    - `crates/orq-core/tests/run_journaled.rs` and `run_resumable.rs` have a `behavior(2)` fake with a review failure, but no case calls it.
    - No case of `run_journal.rs`, `run_resume.rs`, `run_mechanical.rs` or `run_pr_tmpdir.rs` prepares a failing CI or review.
    - So the core's stops stay valid behind a new entry point (choice 2), and the binary's one case changes (choice 15).
    - Item 009's locked Next texts say "(a behavior fix takes a new RED and GREEN)" (`crates/orq-core/tests/run_pr.rs` around lines 506 and 550).
16. Read at f37c4b7: the journal.
    - `Phase` is `#[non_exhaustive]`. `Phase::parse` reads `red` and `green`. The locked `journal_types.rs` asserts `None` only for `Red`, `blue` and the empty text.
    - `JournalFiles` skips, with a notice, a row whose phase it cannot read (item 012 choice 7).
    - Item 012 criterion 10 compares each written row with an exact JSON object. So a key added to every row breaks it, and a key written only on new rows does not.
    - `AgentCli` checks a session file's `phase` with `Phase::parse`. `brief(Phase)` reads `.shipcraft/briefs/<name>.md`.
    - `Rows::start` puts the lock (and the RED commit) on the GREEN's start row of a behavior item. `Rows::ok` puts a lock only when it is given one, as the RED's end row is.
    - The release `shipcraft-orchestrator-v0.1.0` (485269d) has no `orq-adapter-journal`. The journal came with item 012 (e20a338), after the release.
17. Read at f37c4b7: resume.
    - `resume_at` rule (d2) refuses a behavior branch with commits after the commit that closed its lock (`crates/orq-core/tests/resume_decision.rs`, item 013 AC 2).
    - Item 009 step 5 refuses a PR whose head is not HEAD.
    - So a resume after a fix commit meets one of the two unless orq recognises the fix commit first (choice 13).
    - `GitCli::changed_since` diffs from `refs/heads/<base>`, so it takes a branch, never a commit id.
18. Read at f37c4b7: the post-session checks.
    - `GreenFacts::check` (`crates/orq-core/src/lib.rs`, step 7) and the mechanical facts (`crates/orq-core/src/pr/item.rs`) first refuse a session that left the item's branch.
    - Both refuse a session that committed and also left changes ("cannot tell which belong with its commits").
    - The mechanical facts refuse commits that undo each other.
19. Read at f37c4b7: the watcher (`crates/orq-cli/src/main.rs`).
    - On a signal it always stops the running session and ends the open attempt.
    - Once `orq: shipcraft pr started:` was seen, it writes `interrupted_pr_refusal`, whose lines name the PR and not a session.
    - `follow` sets the PR it knows to "none" on every `orq: shipcraft pr started:` line.
    - `AgentCli::stop_session` returns `Option<(Phase, &'static str)>`.

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. The fix session has the GREEN role (`[roles] green`), on both lanes and for both reasons.
   - It changes product code, dependencies or config, never a protected file (choice 8).
   - It makes the existing tests pass, or changes code that no test or rule requires to behave as it does. AGENTS.md says "a behavior change takes the cycle", and once the lock is closed Shipcraft does not enforce that (fact 9). So the prompt tells the session not to change behavior.
   - A finding that needs a behavior change, or a new or changed test, cannot be fixed there. The session says so and commits nothing, and orq stops with "changed nothing", whose Next line points to a new RED and GREEN by hand.
   - So on the behavior lane most Blocking reviews still end with a person. The fix session helps when the review asks for a fix inside the existing contract, and always for a CI failure.
   - Reasons: spec-01 and the roadmap name a fix session. The GREEN role is the one that changes code under existing tests. A RED session from orq is a much larger item (its own lock, the hook's checks and `red --redo`).
   - Item 009's Next lines say "a new RED, then a GREEN" for the behavior lane, and fact 7 shows every review round here so far took a new RED. This item keeps that for anything beyond a fix inside the contract. The PR lists it as the owner's choice. A later item may start a new RED for a review round.
2. A new entry point, `run_with_fixes`, with a new ports struct, `FixPorts`, which `orq run` calls instead of `run_resumable`.
   - `run_pr`, `run_item`, `run_journaled` and `run_resumable` keep their signatures and behavior, so every locked case of fact 15 in `orq-core` keeps passing.
   - `ResumePorts` never grows (item 013). Items 009 and 013 said the rounds item would add its own entry, and its evidence through a new trait.
   - Until the PR stage judges a CI failure or a Blocking review, `run_with_fixes` is `run_resumable`. It makes exactly `run_resumable`'s port calls, prints its lines and appends its rows (criterion 5).
   - Internally, the PR stage gains an optional fix hook, `None` for the older entry points. It is threaded through `item_lane`, `behavior_lane`, `behavior_pr`, the mechanical PR stage and `Resumed::pr`, together with the `JournalRows` the hook writes with.
   - The hook lives inside `pr/journaled/resumable.rs`, or that module widens `ResumePorts`' private fields to its parent. The private `Rows` trait gains a way to write `with_fix` and `with_fix_commit`.
   - The GREEN does not copy `resumable` into a parallel path.
   - One private `const CAPS: Caps = Caps { ci: 2, review: 2 }` serves every `Item::tracked` call and every line that names the cap, so a later configurable cap changes one place.
3. The rounds are item 002's state machine, not a new count.
   - After `Report::Ci { passed: false }` or `Report::Review { approved: false }`, the tracked item's state decides. `Fix` starts a fix session; `Waiting` stops the run with the cap refusal.
   - A round is a failure. With the caps 2 and 2, the second CI failure in a row, or the second Blocking review, stops the run. That allows one fix session in a row for CI and one for review in all.
   - CI's count resets when CI passes, so one run starts at most three fix sessions: CI, then review, then CI.
   - spec-01's criterion "With CI failing twice in a row and a cap of 2, the item stops and asks for a person" holds as written.
4. Which statuses open a round.
   - `shipcraft/ci` `failure`, once the state is `Fix`, reads Shipcraft's CI record at the head (choice 5):
     - a red suite (`code` `suite-red`) with at least one failing case opens a CI round;
     - any other record is the refusal "Shipcraft's CI refused", for example `no-report` (fact 6), which a code fix may not cure;
     - no record is the refusal "no CI record".
   - `shipcraft/ci` `error` opens a CI round only when the record at that head is a red suite with failing cases. Then the record is the fact that the suite failed, whatever state Shipcraft published (fact 11). Any other `error` keeps item 009's refusal (ce) unchanged.
   - `shipcraft/review` `failure` opens a review round. `error` keeps item 009's refusal (re). Item 009 choice 5 says an error is no verdict, and AGENTS.md opens a round only for Blocking findings.
   - Pending or missing statuses keep item 009's refusals.
   - The PR lists the `error` rule as the owner's choice. The first dogfood run with a CI failure records which state Shipcraft published.
5. The CI evidence.
   - The shipcraft adapter reads `<common dir>/shipcraft/runs.jsonl` (facts 5 and 8). It takes the last CI row whose `branch` is the item's branch. Rows of other branches are passed over, because every worktree appends to the same file.
   - That row is the record when its `commit` is the judged head and its `result` is not `passed`, and `<git dir>/shipcraft/output/ci.log` exists.
   - The record holds its `code`, its `reason`, its `failed` case names and the log path.
   - `ci.log` holds no commit id. Every branch in a worktree writes the same `ci.log`, but the row filter skips other branches' rows. So the row ties the log to the head only when the log is not newer than the row: `ci.log`'s modification time, in whole Unix seconds, must be at most the row's `at` + 2 (measured: the mtime was `at` or `at - 1`; a `shipcraft ci` on another branch afterwards moved it 6 s past the item's row). Otherwise there is no record, and orq refuses with "no CI record". A last row at another head means the log may be of another commit, and orq refuses too.
   - The prompt gives the failing case names and the log's path, never the log's bytes. Reasons:
     - the prompt is an argument any local user can read with `ps` (fact 13);
     - test output reaches the log verbatim, secrets included (fact 5);
     - a log can be megabytes;
     - the session runs in the checkout and can read the file.
   - Case names have their control characters dropped and are cut at 200 bytes each.
   - The PR lists this as the owner's choice. The reader exists until Shipcraft shows a CI result through its command line (Status).
   - `shipcraft pr`'s own output is not used: orq captures it but keeps only a refusal, and its CI part is cut at 4096 bytes (fact 5).
6. The review evidence is the PR comment, read through the gh adapter with `gh pr view <n> --json comments` (fact 3). It is not `shipcraft report --findings` (fact 4) and not `shipcraft pr`'s output (fact 2).
   - The adapter takes the newest comment that meets all of these:
     - this account posted it (`viewerDidAuthor` true);
     - its first line starts `**shipcraft: review executed by `;
     - its third line is exactly `CHANGES REQUESTED at <judged head>`.
   - None found is a refusal.
   - The whole comment goes into the prompt, cut at 32,768 bytes, with control characters other than newline and tab dropped.
   - orq does not split Blocking findings from notes, because the headings vary (fact 3). The prompt tells the session to fix the Blocking findings only (AGENTS.md: "only Blocking findings open another round; the others go to notes").
   - Reason for the author rule: the comment goes into an agent's prompt in automatic mode, and anyone who can comment on the PR could forge the marker line.
   - Unlike the CI log, the comment is in the argument list that any local user can read with `ps`. A later item may pass it by file. The PR lists both as the owner's choice.
   - Parsing JSON stays in the adapter (ADR-003, ADR-004).
7. The prompt.
   - Shipcraft has no fix brief (fact 1), so orq writes a short frame, as item 010 did for the mechanical lane. The frame adds only the rules a fix needs beyond the brief (the lines under Behavior). The protected-path rule of choice 8 is the only one orq checks.
   - On the behavior lane it embeds `.shipcraft/briefs/green.md` as Shipcraft wrote it, read right before each fix session. One line after the brief overrides its "Start from the RED commit": a fix starts from the judged head.
   - On the mechanical lane there is no brief, as in item 010.
   - It carries the frozen interface block of the GREEN's prompt (spec-03: "what GREEN received plus …"), or the line the item's lane uses when there is none.
   - The frame names the protected paths itself, because `green.md` says "locked file" and no lock is open after the close.
8. What a fix may not change:
   - `.shipcraft.toml`, or anything under `.shipcraft/` (locks and briefs). Core checks this itself, as item 010 keeps its lock-path rule in core.
   - A path matched by `.shipcraft.toml`'s `test_globs`, or a path equal to a whitespace-separated token of its `test_command` or `check`, the `{junit}` token ignored (the runner, fact 9). The shipcraft adapter answers these (`protected`), with the glob rules of fact 10: `*` matches one segment, `**` any number of segments, and any other glob character is an error.
   - Two glob rules are orq's own reading, not measured:
     - `**` also matches zero segments;
     - a `*` inside a segment with other characters (`docs/*.md`) stays inside that segment.
     The first errs toward protecting more. The second would protect less if Shipcraft's `*` crossed a `/`, which fact 10 shows it does not for a whole segment.
   - orq reads the config once before the session (`protected(&[])`), so a bad config is refused before a paid session.
   - orq checks the rule as a fact twice:
     - on the files the session left, before orq commits them;
     - on every path the fix's commits changed since the judged head (`git diff --name-only --no-renames <judged head> HEAD`), before `shipcraft pr`.
   - A hit is refused, and nothing is reverted (orq never rewrites a branch).
   - Reasons:
     - once the lock is closed, Shipcraft's hook and CI accept an edit of a locked test or of the runner (fact 9), so orq's check is the only guard before the review;
     - the globs cover the mechanical lane, which has no lock, and a test the fix adds, which no lock lists.
   - The mechanical lane may change tests in its first session (item 010), but not in a fix. A fix that needs a test change goes to a person.
   - The PR lists this as the owner's choice.
9. The facts after a fix session, in order. This is the GREEN's table (item 007, fact 18), applied to the judged head.
   1. The session must end with exit 0 within its time.
   2. The item's branch must still be checked out. A session on another branch would make `shipcraft pr` push that branch.
   3. HEAD is read. If it moved, the judged head must still be an ancestor of HEAD.
   4. Then the working tree decides:
      - moved, with changes left: refused as a partial fix;
      - not moved, with no change: "changed nothing";
      - not moved, with changes: those paths are checked (choice 8), then orq commits them as `fix: <ci|review> round <r> for item <id>` (`stage_all`, `commit`, as item 010 does when a session cannot commit), and HEAD is read again;
      - moved, with no change: on to step 5.
   5. The paths the fix's commits changed since the judged head must not be empty (commits that undo each other are refused, as item 010 does), and none may be protected.

   A session that failed to start, ended badly or broke a rule is refused too. An open lock needs no check of its own: a lock file is under `.shipcraft/`, so it is protected.
10. The loop.
    - After a good fix, orq runs item 009's steps 2 to 7 again at the new head: HEAD, `shipcraft pr` with the same title and body, the PR, the statuses, and the table.
    - A refusal of `shipcraft pr` itself (`Missing`, `Failed`) still stops the run. So does a PR that is not open or whose head is not HEAD.
    - The mechanical lane loops the same way, because its PR stage is item 009's.
11. The caps are the constant `Caps { ci: 2, review: 2 }` that every caller already uses (fact 14).
    - No `[orq]` table. Shipcraft tolerates one (fact 12), but every lock hashes `.shipcraft.toml`, and a change to it is refused while a lock is open. So the file is a poor home for orq's settings. A later item picks one.
    - The roadmap's "Round caps configurable" waits. The PR lists this as the owner's choice.
12. Journal rows.
    - A fix session is an attempt of a new phase, `Phase::Fix` (name `fix`), numbered 1 + the highest `fix` attempt of the item (item 012 choice 15).
    - Its start row has:
      - the GREEN role;
      - on the behavior lane, the lock the item resumed or ran with, as `Rows::start` writes it for a GREEN, with no RED commit;
      - on the mechanical lane, no lock;
      - two new keys: `reason` (`ci` or `review`) and `head` (the judged head).
    - Its `ok` end row has one new key, `fix_commit` (HEAD after the fix).
    - A refused or failed fix ends as item 012 says (`refused` or `failed`), and a signal ends it as `interrupted`.
    - The new keys are written only on fix rows, so every row an earlier item writes stays byte-equal (fact 16). `v` stays 1 (item 012 choice 2: a new key keeps `v: 1`).
    - No released orq reads the journal (fact 16). The unreleased orq of items 012 to 014 cannot read the phase `fix`, so it skips those rows with its skipped-line notice and numbers the other phases as before.
    - A `fix` start row with no readable `reason` or `head` is a skipped line.
    - The session file names the phase `fix` (`AgentCli` checks it with `Phase::parse`, fact 16).
    - The PR stage itself still writes no row (item 012 choice 8).
    - `Phase::name`'s doc changes to "red and green name their brief; fix uses green's".
13. Resume and the round count. `run_with_fixes` resumes as `run_resumable` (item 013), with three additions.
    - The replay. The rounds are rebuilt from the journal, never started at 0.
      - Once per run, right before the PR stage's first judgement (never again in the loop), orq replays the item's `fix` start rows into the tracked item. It takes the rows that come after the last green start row of the item, read or appended in this run, in file order (an item started over has a newer green row).
      - A row whose `head` is the head now judged is not replayed: the live statuses judge that head.
      - Each replayed row gives `Report::Head(head)`, then:
        - for `ci`: `Report::Ci { passed: false }`;
        - for `review`: `Report::Ci { passed: true }` and `Report::Review { approved: false }` (a review is judged only after CI passed).
      - On the fresh path every read fix row comes before this run's green start, so nothing is replayed.
      - So a run at the cap repeats the cap refusal and starts no session.
    - A second session at the same head. When the state is `Fix`, orq looks at the item's newest `fix` attempt (read, closed at step 7, or appended in this run). If its `head` is the head now judged and it ended `refused` or `failed`, orq refuses before any other read for the round. An `interrupted` attempt repeats its round.
      - Without this rule, each `orq run` after a refused fix would rebuild the same round at the same head and start another paid session. An autonomous loop would never stop.
      - The PR lists this as the owner's choice.
    - A fix commit.
      - When it applies: on the item's branch, after item 013's facts are read (behavior: right after `changed_by_head`; mechanical: right after `shipcraft.status()`), the item has a `fix` attempt that ended `ok` with a `fix_commit`, the tree has no change, and no lock is open. Only then does orq read `history.head()`.
      - Take the newest such attempt. When its `fix_commit` equals HEAD, the item resumes at the PR stage without `resume_at`, whose rule (d2) would refuse (fact 17). It uses that attempt's start-row lock (none on the mechanical lane).
      - Later `fix` attempts that ended `refused`, `failed` or `interrupted` do not change this.
      - At the PR stage:
        - a PR whose head is that attempt's `head` (the fix is not pushed yet), or no PR, runs `shipcraft pr`;
        - a PR at HEAD is judged;
        - any other state is item 013 choice 9's.
      - Otherwise `resume_at` decides, as in item 013.
      - `history.head()` is read only when such a row exists, so a journal with no `ok` fix row gives exactly `run_resumable`'s port calls.
14. Output.
    - New progress lines:
      - `orq: ci failed at <head>: <description> (round <r> of 2)` and `orq: review requested changes at <head>: <description> (round <r> of 2)`, once a round is judged;
      - `orq: fix started: <role> (<ci|review> round <r> of 2) at <head>`;
      - `orq: fix ended: <how>`, with item 007's `exit <n>`, `timed out after <s> s` or `ended by a signal`;
      - `orq: commit: fix: <reason> round <r> for item <id>`, when orq commits;
      - `orq: fix final message:` and `orq: > <line>` lines, before a refusal after the session;
      - `orq: fix committed at <new head>`.
    - When `shipcraft pr` refused, its quote lines (item 009 choice 6) come before the round's line.
    - Every refusal is three lines. Exit codes are spec-04's: 0 done, 1 refused, 128 + n after a signal.
15. The changed locked case.
    - `orq run` now acts on a Blocking review, so `review_changes_requested_quote_shipcraft_and_stop_before_wait` observes a different end, and this item's intent says so. Item 009 criterion 22 is the precedent.
    - Its fake `gh` answers only `pr view … --json number,state,headRefOid,mergeCommit,url` and the status read, and exits 97 for anything else. So the comment read fails, and orq refuses before any fix session.
    - The case keeps its name, fakes and repository, and changes only the asserts criterion 27 lists.
16. Signals.
    - A fix round runs from `orq: fix started:` to `orq: fix committed at`.
    - A signal during it stops the fix session's process group and ends the `fix` attempt as `interrupted` (item 012). The watcher then writes a new pure refusal, `interrupted_fix_refusal`, instead of `interrupted_pr_refusal`. Its Next line says how to drop the unpushed fix, commits included.
    - The watcher learns the round and its judged head from `orq: fix started:`.
    - `orq: shipcraft pr started:` keeps a PR the run already read. A signal during the second `shipcraft pr` writes `interrupted_pr_refusal(…, Some((n, url)))`.

## Behavior

### `run_with_fixes` (`orq-core`)

`run_with_fixes(project, item, base, timeout, poll, &ports, progress)`. It is `run_resumable` (item 013) with the PR stage's judgement changed as below. "As `run_resumable`" means the same port calls in the same order, the same progress lines, the same rows and the same result or refusal. The first refusal ends the run. From the run lock on, every return calls `lock.release()` once, as the last port call.

1. Steps 1 to 7 of `run_resumable` and its resume path stay unchanged, with these exceptions only:
   - the fix-commit check of choice 13 on the resume path;
   - the replay of choice 13, once, right before the PR stage's first judgement.
2. The PR stage is item 009's steps 2 to 7 (item 013 choice 9 on a resume). Step 6's table changes for these rows only:
    - `shipcraft/ci` `failure`, or `error` with a CI record that is a red suite with failing cases (see 3). Report `Report::Ci { sha: <head>, passed: false }`. Then print the quote lines if `shipcraft pr` refused, and the progress line `orq: ci failed at <head>: <description> (round <r> of 2)`, where `<r>` is `rounds().ci_failures`.
    - `shipcraft/ci` `success` and `shipcraft/review` `failure`. Report `Report::Review { sha: <head>, approved: false }`. Then print the quote lines if `shipcraft pr` refused, and `orq: review requested changes at <head>: <description> (round <r> of 2)`, where `<r>` is `rounds().review`.
    - Every other row of item 009's table is unchanged, with its texts.

    Then the tracked item's state decides:
    - `Waiting` gives the cap refusal (below).
    - `Fix` gives the same-head check of choice 13, then the round (3 to 6).
3. The evidence.
   - For a CI round: `shipcraft_fix.ci_record(<git dir>, <common dir>, <branch>, <head>)`. The dirs are the ones step 2 and step 4 of `run_resumable` read (no new `VcsDirs` call).
     - For `error`, this read comes before the report of step 2. Anything but a red suite with failing cases gives item 009's refusal (ce) unchanged, with no report.
     - For `failure`, `Ok(None)` is the refusal "no CI record". A record that is not a red suite with failing cases is the refusal "Shipcraft's CI refused".
   - For a review round: `notes.blocking_review(<n>, <head>)`. `Ok(None)` is the refusal "no review comment".
   - Port errors give item 006 choice 17's what and Why lines with item 009 choice 11's Next line.
4. The brief, on the behavior lane only: `briefs.brief(Phase::Green)`. `Ok(None)` is the refusal "no GREEN brief". Then, on both lanes, `shipcraft_fix.protected(&[])` checks the config. Errors are handled as in 3.
5. The session.
   - Progress `orq: fix started: <green role> (<reason> round <r> of 2) at <head>`.
   - The start row (choice 12) is appended.
   - Then `agents.run(SessionRequest::new(<green role>, Phase::Fix, <root>, <FixPrompt>, timeout).with_session_dir(<git dir>))`.
   - A start-row append error, or `run`'s `Err`, is refused as item 006 choice 17 says, with the fix Next line.
   - Progress `orq: fix ended: <how>`.
6. The facts (choice 9). Each failure ends in the session's final message lines (if any) and a refusal. Port errors from here on use the fix Next line. In order:
    1. The session ended with exit 0 and did not time out. Else: "did not end cleanly".
    2. `vcs.current_branch()` is `<branch>`. Else: "left the branch".
    3. `history.head()` is parsed as a `Sha` (`<new>`). When `<new>` is not `<head>`: `history.contains(<head>)`; false is "rewrote".
    4. `vcs.changed_paths()`:
       - moved and not empty: "partial fix";
       - not moved and empty: "changed nothing";
       - not moved and not empty: the protected rule (core's paths, then `shipcraft_fix.protected(<those>)`). Any hit is "protected paths (left in the tree)". Else `vcs_write.stage_all()`, `vcs_write.commit("fix: <reason> round <r> for item <id>")`, progress `orq: commit: fix: <reason> round <r> for item <id>`, and `history.head()` again as `<new>`. A commit error is item 007's commit refusal with the fix Next line.
    5. `range.changed_from(<head>)`. Empty is "commits change nothing". Else the protected rule on those paths; any hit is "protected paths (committed after <head>)".
    6. The `ok` end row with `fix_commit` `<new>`, then progress `orq: fix committed at <new>`.

    Then item 009's steps 2 to 7 again, at the new HEAD, and step 2's table again.
7. `Ok(ItemRun)` once the PR is merged, as `run_resumable`'s. The `ItemRun`'s head is the last judged head.

"The protected rule" for a list of paths:
- core marks each path that is `.shipcraft.toml` or starts with `.shipcraft/`;
- then it calls `shipcraft_fix.protected(<the list>)`;
- the hits are the paths marked by either, in the list's order, each named once.

The refusals, by `orq`, exactly. The placeholders:
- `<n>` and `<url>`: the PR's number and url;
- `<head>`: the judged head;
- `<new>`: HEAD after the session;
- `<d>`: the status's description (item 009 choice 17's rule);
- `<agent>`: the green role's agent;
- `<how>`: as in step 5.

"The fix Next line" is:

`Next: check git status and git diff --name-only <head> HEAD on <branch> for test files, .shipcraft.toml and .shipcraft/ before you keep anything (orq pushed nothing after PR #<n>'s head); finish the fix by hand on <branch> (to drop the fix: git stash push --include-untracked, then git reset --keep <head>), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>; orq run starts no second fix session at <head>`.

- The CI cap: `orq refused: item <id> reached its CI round cap on PR #<n> (2 failures in a row)`, `Why: shipcraft/ci is <failure|error> at <head>: <d>; orq starts no fix session past the cap, and the item waits for a person`, `Next: read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir) and fix the failure on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- The review cap: `orq refused: item <id> reached its review round cap on PR #<n> (2 reviews with Blocking findings)`, `Why: shipcraft/review is failure at <head>: <d>; orq starts no fix session past the cap, and the item waits for a person`, `Next: read the review on <url> and start a review round on <branch> as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- No CI record: `orq refused: no CI record of Shipcraft at <head>`, `Why: shipcraft/ci is failure at <head>: <d>, but Shipcraft's last CI run record on <branch> is not a failed run at <head>, or <git dir>/shipcraft/output/ci.log is missing`, `Next: run shipcraft ci --base <base> on <branch> to see the failure, fix it as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- Shipcraft's CI refused: `orq refused: Shipcraft's CI refused at <head> (<code, or no code when empty>)`, `Why: <the record's reason, control characters dropped>`, `Next: run shipcraft ci --base <base> on <branch>, fix what it says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- No review comment: `orq refused: no review comment for <head> on PR #<n>`, `Why: shipcraft/review is failure at <head>: <d>, and no comment this account posted says CHANGES REQUESTED at <head>`, `Next: read the review on <url> and start a review round on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- No GREEN brief: `orq refused: no GREEN brief for the fix session`, `Why: .shipcraft/briefs/green.md does not exist, and the fix session of a behavior item follows it`, item 009 choice 11's Next line.
- Same head again: `orq refused: fix attempt <a> of item <id> already ended <refused|failed> at <head>`, `Why: orq starts another fix session for the same failure only after a person changed something`, `Next: fix it by hand on <branch>, or start a review round as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- Did not end cleanly: `orq refused: the fix session did not end cleanly (<agent>, <how>)`, `Why: orq judges a fix only after a session that exited 0 within its time`, the fix Next line.
- Left the branch: `orq refused: the fix session left <branch>: <current> is checked out`, `Why: orq reads a fix's facts only on the item's branch`, the fix Next line.
- Rewrote: `orq refused: the fix session rewrote <branch>`, `Why: <head>, the PR head CI and review judged, is no longer an ancestor of HEAD <new>; orq judges only commits on top of it`, the fix Next line.
- Partial fix: `orq refused: the fix session left a partial fix (<agent>, <how>)`, `Why: it committed after <head> and left <k> changed path(s) uncommitted, and orq cannot tell which belong with its commits`, the fix Next line.
- Changed nothing: `orq refused: the fix session changed nothing (<agent>, <how>)`, `Why: no commit on <branch> after <head> and no change in the working tree`, `Next: read the fix session's final message above, if any; if the fix needs a behavior change or a new or changed test, run a new RED, then a GREEN on <branch> as AGENTS.md says; otherwise fix it by hand; then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- Commits change nothing: `orq refused: the fix session's commits change nothing against <head>`, `Why: its commits undo each other, so CI and review would judge the same tree again`, the fix Next line.
- Protected paths: `orq refused: the fix session changed protected paths on <branch>: <paths joined by ", ">`, `Why: a fix changes no test file (the test globs of .shipcraft.toml), no file its test_command or check names, no .shipcraft.toml and nothing under .shipcraft/; with no open lock, Shipcraft's hook allows it, so orq checks it (<left in the tree|committed after <head>>)`, `Next: set the fix aside (git stash push --include-untracked, then git reset --keep <head> on <branch>; orq pushed nothing after PR #<n>'s head) or undo its changes to those paths in a new commit; never run shipcraft pr while they are on <branch>; then finish the fix by hand, run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`. orq commits nothing in the first case.

Below is the progress of a behavior item fixed by claude in one commit `<f>`. Its first review requested changes (Shipcraft refused). The fix commit was approved. Item 009's lines come up to the review, then this item's:

```text
orq: shipcraft pr started: feat: item <id>, <title>
orq: shipcraft pr ended: refused
orq: pr #13 <url> at <g>
orq: ci passed at <g>: on this machine: CI passed
orq: shipcraft pr refused:
orq: > shipcraft refused: PR #8 is not ready: review requested changes
orq: > Why: merging requires green CI and review on the latest PR commit
orq: > Next: fix what the layer reported, commit and run shipcraft pr again
orq: review requested changes at <g>: on this machine: CHANGES REQUESTED, Blocking 1 (codex) (round 1 of 2)
orq: fix started: claude (review round 1 of 2) at <g>
orq: fix ended: exit 0
orq: fix committed at <f>
orq: shipcraft pr started: feat: item <id>, <title>
orq: shipcraft pr ended: exit 0
orq: pr #13 <url> at <f>
orq: ci passed at <f>: on this machine: CI passed
orq: review approved at <f>: on this machine: APPROVE, Blocking 0 (codex)
orq: waiting for your merge of PR #13 (shipcraft merge 13, or the button on <url>); orq never merges
orq: merged <m>
orq: done: item <id>
```

### `FixPrompt` (`orq-core`)

Its text, exactly, with lines joined by `\n` and no newline at the end. `<Reason>` is `CI` or `the review`; `<reason>` is `ci` or `review`.

```text
You are the FIX session, with the GREEN role. Fix what <Reason> reported at <head> on the checked-out branch: <reason> round <r> of <cap>.

----- .shipcraft/briefs/green.md -----
<the brief, its trailing newlines removed>
----- end of .shipcraft/briefs/green.md -----
This is a fix after the lock closed: start from <head> on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.

Item <id>: <title>
Item file: <item path>

<the interface block>

<the evidence block>

A fix changes product code, dependencies or config only. Never change, add or delete a file matched by the test globs of .shipcraft.toml, a file its test_command or check names, .shipcraft.toml itself or anything under .shipcraft/: orq checks your commits and stops if one does.
A fix makes the existing tests pass or changes code no test or rule requires to behave differently; a fix that changes behavior (AGENTS.md: a behavior change takes the cycle) needs a new RED: change nothing, commit nothing, and say why.
If the fix needs a new or changed test, or a test looks wrong, change nothing, commit nothing, and say why: a person then starts a new RED, as AGENTS.md says.
Stay on the checked-out branch: never switch, amend, rebase or reset it.
Commit the fix on the checked-out branch once the tests it affects pass. If you cannot commit (for example in a sandbox that denies writes under .git), leave the change in the working tree and exit; orq commits it.
Never push, never run shipcraft red, shipcraft pr or shipcraft merge, and open no PR: orq runs shipcraft pr after you.

Environment variables (names only): none
Do this fix only, and start no other session.
```

With no brief (the mechanical lane), the four lines from `----- .shipcraft/briefs/green.md -----` to `This is a fix after the lock closed: …` are one line: `No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.`

The interface block is `PhasePrompt`'s, word for word:
- with an interface: `----- frozen interface (from the item file: the tests call it, and no phase changes it) -----`, the interface, `----- end of frozen interface -----`;
- a behavior item with none: `No frozen interface in the item file.`;
- a mechanical item: `MechanicalPrompt`'s line, `No frozen interface: the mechanical lane changes no behavior.`

The CI evidence block:
- `<state>` is `failure` or `error`;
- each case name has its control characters dropped and is cut at 200 bytes at a character boundary;
- the cases are joined by `, `, at most 20, then `, and <k> more`.

```text
shipcraft/ci is <state> at <head>: <description>
Failing cases in Shipcraft's run record: <cases>
Shipcraft's CI log: <log path> (read it there; orq does not copy it)
```

The review evidence block. The comment is prepared in this order:
1. every control character other than `\n` and `\t` is dropped (`\r` included);
2. trailing newlines are removed;
3. past 32,768 bytes, it is cut at the last character boundary at or before that byte. Then the line `(cut at 32768 bytes; the whole review is on <url>)` follows the comment, right before `----- end of the review -----`.

```text
shipcraft/review is failure at <head>: <description>
----- the review on <url> -----
<the comment, as above>
----- end of the review -----
Fix its Blocking findings only; its notes are not part of this round (AGENTS.md).
```

`<description>` drops every control character, as item 009 choice 17 says.

### `interrupted_fix_refusal` (`orq-core`)

`interrupted_fix_refusal(signal, branch, (n, url), head, session)` returns `Refusal::new("orq", "orq run was interrupted", <why>, <next>)`. Pure.

- `session` `Some((_, agent))`: `Why: orq got <signal> during the fix session (<agent>) for PR #<n> and stopped that session's process group`.
- `None`: `Why: orq got <signal> during a fix round for PR #<n>, while no agent session ran`.
- `Next: PR #<n> stays open at <url>; the fix is not pushed: set its files aside with git stash push --include-untracked and, if git log <head>..HEAD lists commits, drop them with git reset --keep <head>, then run orq run again; or check git diff --name-only <head> HEAD for test files, .shipcraft.toml and .shipcraft/, finish the fix by hand, run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.

### The adapters

- `ShipcraftCli` implements `ShipcraftFix`.
  - `ci_record(git_dir, common_dir, branch, head)` reads `<common_dir>/shipcraft/runs.jsonl`.
    - A missing file is `Ok(None)`.
    - A CI row is a line that is a JSON object with `"layer":"ci"` and `"branch":<branch>`. Other lines, and lines that are not JSON, are passed over.
    - The last such row is the record when all of these hold:
      - its `commit` is `head` (case ignored);
      - its `result` is a string other than `passed`;
      - `<git_dir>/shipcraft/output/ci.log` is a file;
      - its `at` is a number, and the modification time of `<git_dir>/shipcraft/output/ci.log`, in whole Unix seconds, is at most `at` + 2.
    - The record holds `code` (a string; missing is empty), `reason` (a string; missing is empty), `failed` (each string entry of an array, in order; missing is empty) and the log path.
    - Otherwise `Ok(None)`.
    - An I/O error other than not found is `Failed { what: "shipcraft runs", detail: "cannot read <path>: <io::Error>" }`.
  - `protected(paths)` reads `test_globs`, `test_command` and `check` from the project's `.shipcraft.toml`, as `roles` reads that file (item 003).
    - It returns, in the given order, each path that matches a glob or equals a whitespace-separated token of `test_command` or `check` (the `{junit}` token is ignored).
    - Matching: both the glob and the path are split on `/`. A glob segment `**` matches zero or more path segments. Any other glob segment matches exactly one path segment, where `*` matches any run of characters (dot files included) and every other character matches itself.
    - A glob with `?`, `[`, `]`, `{` or `}` is `Failed { what: "shipcraft config", detail: "test glob <g> uses a pattern orq does not read" }`.
    - A missing or empty `test_globs`, or one that is not an array of strings, is `Failed { what: "shipcraft config", detail: <what is wrong> }`.
    - A missing `check` is no token. A `test_command` or `check` that is not a string is `Failed { what: "shipcraft config", .. }`.
    - It does not apply core's `.shipcraft.toml` and `.shipcraft/` rule.
- `GhCli` implements `ReviewNotes`. `blocking_review(n, head)` runs `gh pr view <n> --json comments` (item 009 choice 12's program, folder, input and environment).
  - stdout is one JSON object whose `comments` is an array. Each entry needs a string `body` and a boolean `viewerDidAuthor`.
  - The result is the last entry that meets all of these:
    - `viewerDidAuthor` is true;
    - its body's first line starts with `**shipcraft: review executed by `;
    - its third line (lines split on `\n`, a `\r` before it dropped) is exactly `CHANGES REQUESTED at <head as as_str>`.
  - It returns that body with control characters other than `\n` and `\t` dropped. With no such entry: `Ok(None)`.
  - Anything else is `Failed { what: "gh pr view", detail }`. Exits are handled as item 009's `GhCli` does. It never writes.
- `GitCli` implements `VcsRange`. `changed_from(from)` runs `git diff --name-only -z --no-renames <from as_str> HEAD --` and returns the paths sorted. A failure is `Failed { what: "git diff", .. }` (item 006's rule).
- `JournalFiles`.
  - Writing: a `fix` start row has the keys of item 012's start row plus `"reason":"ci"|"review"` and `"head":"<sha>"`. An end row with `fix_commit` set has the end row's keys plus `"fix_commit":"<sha>"`. No other row gains a key.
  - Reading:
    - the `phase` `fix` comes from `Phase::parse`;
    - a `fix` start row needs `reason` (`FixReason::parse`) and `head` (`Sha::parse`), else it is a skipped line;
    - an end row's `fix_commit` is read when it is a string `Sha::parse` accepts, and ignored when missing or null. A present value that does not parse makes the line skipped.
- `AgentCli`: no code change is expected (the session file's phase is `Phase::name`, checked with `Phase::parse`). Criterion 22 checks it.

### The command line

- `orq run <project> <item>` builds item 013's ports, then `FixPorts::new(&<ResumePorts>, &shipcraft, &gh, &git)`, and calls `run_with_fixes` instead of `run_resumable`. Nothing else changes.
- The watcher's `follow` changes:
  - It also reads `orq: fix started: <role> (<reason> round <r> of 2) at <head>`, which starts a fix round. It keeps `<head>` (the text after the last ` at `, parsed with `Sha::parse`).
  - `orq: fix committed at ` ends the round.
  - `orq: shipcraft pr started: ` keeps a PR already read in this run.
- A signal during a fix round, with the PR known, writes `interrupted_fix_refusal(<signal>, <branch>, (<n>, <url>), <head>, <the stopped session>)`. Otherwise the watcher works as today.
- `--dry-run`, `--version`, the usage errors and the usage line do not change.

### Limits and open points for later items (not tested here)

- The live check, by hand, recorded in this item's PR.
  - The project is a throwaway one of fact 5's shape (no remote), with Shipcraft's hooks installed and a mechanical item.
  - The item's branch already holds a commit that breaks a test. Its journal holds the `ok` green rows of item 013 criterion 20 (b), so `orq run` resumes at `pr`.
  - A `shipcraft` wrapper first on `PATH` passes every command to the real Shipcraft except `pr`. For `pr`, it runs the real `shipcraft ci --base main` and writes the files a fake `gh` serves: the PR at HEAD, `shipcraft/ci` `failure` or `success` from the real exit, and an approving review.
  - The real claude is the green role.
  - The PR records:
    - the real `runs.jsonl` row and `ci.log` path the adapter read;
    - `orq: ci failed at …` and `orq: fix started: claude (ci round 1 of 2) at …`;
    - claude's fix commit and orq's checks;
    - the second real CI passing;
    - the merge read from the fake `gh`;
    - the journal's `fix` rows.
  - Then, read-only against GitHub:
    - `blocking_review(14, 75c47c9c3e5d5b2a5c73c5b8edf799d552dfd416)` gives PR 14's first review comment;
    - `(14, da3d2611c1527d067233ffc7147cd6f229419e5c)` gives `None` (an approval);
    - `(13, d3ac435cd63faaaccdb3a882b31492ddcb140be8)` gives PR 13's first comment.
  - Not checked live: the state Shipcraft publishes for a red suite (choice 4, fact 11), a real review round with a real `shipcraft pr` and push, and GitHub's statuses after a fix. The first dogfood run with a CI failure or a Blocking review records them.
- A review round on the behavior lane is a GREEN-role fix with no new RED (choice 1). A Blocking finding that needs a behavior change or a test ends with "changed nothing", and a person runs the round. A later item may start a new RED there.
- The caps are the constants 2 and 2 (choice 11). A later item makes them configurable, outside `.shipcraft.toml` or in it once a lock-free way exists. `FixPorts` never gains a required argument. A later item may add an optional builder such as `with_caps`.
- Item 009's texts `orq run does not run fix rounds yet` (refusal (ce)) and `orq run does not run review rounds yet` (refusal (re)) stay, because locked cases assert them. `run_with_fixes` still prints them for an `error` with no red-suite record. The first is now half true. A later item changes them with their tests.
- `Waiting` has no way out.
  - The round that reaches the cap writes no journal row, so `status`, `pending` and `report` must re-read the statuses, or a later item adds a row for it.
  - A round run by hand outside orq writes no row, so the replay keeps counting the earlier fix rows.
  - Leaving `Waiting` (`orq answer`) needs a row that resets the replay, which a later item defines.
- Rounds are rebuilt from fix rows only. A CI pass that no fix row follows is not in the journal, for example when the run then stopped for a review `error`, a pending status, a wait refusal or a signal. After such a stop, the next CI failure can reach the cap after one failure in a row. This errs toward stopping.
- A replayed fix row at the head now judged is not replayed (choice 13). So when an interrupted review fix at `<head>` is followed by a CI failure at the same `<head>` (a flaky CI), the review count is one short.
- Resume after a fix commit needs the fix's `ok` row (choice 13).
  - Suppose a fix committed but its `ok` row is missing (orq killed between the commit and the row).
  - On the behavior lane, item 013's rule (d2) refuses it, and its Next line speaks of a new RED.
  - On the mechanical lane, the PR's head is not HEAD, and item 009 step 5 refuses.
  - A person checks `git diff --name-only <head> HEAD` for protected paths, then runs `shipcraft pr` or drops the commits.
- Several Next lines suggest `git reset --keep <head>`, which a person runs on unpushed commits. orq itself never rewrites a branch.
- Some right fixes are refused (choice 8): a fix that touches a fixture under the test globs, and a fix session that merges the base into the branch (the diff then holds other items' test files). A person does those.
- A fix may still weaken the suite through build or test config that `test_command` does not name, for example `Cargo.toml` test targets or the workspace members. Only the review that `shipcraft pr` runs after each fix judges it.
- `protected` reads the config from the working tree after the session. The config is checked before the session too, and `.shipcraft.toml` is always protected, so a session that edits it is refused. If the edit broke the config, the refusal is a "shipcraft config" port error.
- The CI record ties the log to the head through `runs.jsonl`. A `shipcraft ci` run by hand on the same branch after `shipcraft pr` writes a newer row. At another head orq refuses. At the same head, a newer log written within 2 s of the row, or one written by another worktree of the same branch, is still read.
- `ci.log` holds every test's output (fact 5). The fix session reads it in the checkout, as any session can. orq never copies it into a prompt, a row or a line.
- The review comment is in the fix session's argument list, which any local user can read with `ps` (fact 13). A later item passes it by file.
- A review comment from another account is never read, even a real one Shipcraft posted from another machine with another account. orq then refuses with "no review comment".
- Not measured: whether Shipcraft posts a new `CHANGES REQUESTED at <head>` comment when it reuses a failing verdict (item 009 fact 8, `verdict … reused (same file versions)`). If it does not, orq refuses with "no review comment".
- The comment is cut at 32,768 bytes. Measured comments are under 7,100 characters.
- The unreleased orq of items 012 to 014 skips `fix` rows with a notice (choice 12). A `fix` session file written by this orq is "not a session line orq wrote" for it, so it refuses. That is safe.
- A `fix` start row that is skipped for a bad `reason` or `head` does not count toward the attempt numbers. The next fix attempt may reuse its number.
- An item with more than one RED (a review round run by hand) is not handled specially. The fix row's lock is the lock the run resumed or ran with. A later item decides which lock `ItemRun::lock` names then.
- After a fix, `pull_request(<branch>)` may name a PR other than the first round's, if someone closed the old one and `shipcraft pr` opened a new one. Nothing refuses it, and the cap lines name the new number.
- After a refused or failed fix, orq refuses a second fix session at the same head (choice 13). After a fix that failed only because the agent was missing, a person runs the round by hand.
- `shipcraft pr` runs again after each fix: a full local CI run and a paid review per round (item 009 measured 58k to 85k tokens per review).
- If Shipcraft ships a fix brief one day, orq does not read it. A later item reads `brief(Phase::Fix)` first.
- Item 013's limits on the probe, the dirty tree and a leftover `shipcraft pr` still hold, and so do items 007 to 012's limits. A leftover `shipcraft pr` after a kill during a fix round is not seen.

### Samples the fakes replay

- `crates/orq-adapter-github/tests/fixtures/pr-comments-14.json`: live (fact 3). It is the exact stdout of `gh pr view 14 --json comments`: 9,460 bytes, sha256 `1eb48b62ec422a370f125e677934ff9db095562a463d731570d9d1e3d007e841`.
  - The orchestrating session captures it read-only before the RED and checks the hash. If GitHub now returns other bytes, it records the new hash in the PR.
  - The RED copies the file and checks the same hash.
- `pr-comments-made.json` is made from it and tagged in its name. Its entries, in order:
  1. the first comment, with `"viewerDidAuthor":false`;
  2. an APPROVE comment at another head;
  3. the first comment again, with `"viewerDidAuthor":true` and a body whose third line names `0000000000000000000000000000000000000000`;
  4. a measurement comment;
  5. a second `CHANGES REQUESTED at 0000000000000000000000000000000000000000` comment with `"viewerDidAuthor":true` and a different body (`… Blocking 1: newer …`).
- `crates/orq-adapter-shipcraft/tests/fixtures/`, made from fact 5's row shape and this checkout's rows, all on branch `item/002-rounds-and-sha` unless named:
  - `runs-ci-failed.jsonl`, in order:
    - a `hook` row;
    - a `ci` row `passed` at commit `A`;
    - a `review` row;
    - a `ci` row `refused` with `code` `suite-red`, `reason` `the suite fails at HEAD and there is no open cycle` and `failed` `["t::a","t::b"]` at commit `B`;
    - a `merge` row;
    - a `ci` row `passed` at commit `D` on branch `item/901-readme-word`.
  - Every `ci` row in these samples has a numeric `at` (Unix seconds), strictly increasing in file order.
  - `runs-ci-passed.jsonl`: the same, with the `ci` row at `B` `passed`.
  - `runs-ci-failed-then-passed.jsonl`: a `ci` row `refused` at `B`, then a `ci` row `passed` at `B`.
  - `runs-ci-no-report.jsonl`: one `ci` row of fact 6's shape at `B` (`code` `no-report`, no `failed` key).
  - `runs-ci-upper.jsonl`: `runs-ci-failed.jsonl` with the commit of the row at `B` written in upper case.
- `crates/orq-cli/tests/fixtures/`:
  - `pr-comments-14.json`: the same live sample.
  - `status-ci-failure-made.json`: item 009's `status-68d2538-success.json` with `shipcraft/ci` `failure` and the description `on this machine: shipcraft ci failed (exit code 1)`, and no review status.
  - `shipcraft-pr-ci-failure-made.txt`, in order:
    - the approval sample's lines up to `shipcraft: CI on this machine: …`;
    - `shipcraft: shipcraft/ci failure: on this machine: shipcraft ci failed (exit code 1)`;
    - the three lines `shipcraft refused: PR #13 is not ready: CI failed`, `Why: merging requires green CI and review on the latest PR commit`, `Next: fix what the layer reported, commit and run shipcraft pr again`.
  - `runs-ci-row-made.jsonl`: one `ci` row of fact 5's shape, with `"branch":"item/002-rounds-and-sha"`, `"code":"suite-red"` and `"failed":["t::a"]`, `<HEAD>` for the commit and `<AT>` for `at`, which the fake replaces.
- Reused unchanged: items 009 to 013's fixtures of `crates/orq-cli/tests/fixtures/`:
  - `shipcraft-pr-approve.txt`, `shipcraft-pr-changes-requested.txt`;
  - `pr-view-13-open-made.json`, `pr-view-13-merged.json`;
  - `status-68d2538-success.json`, `status-d3ac435-review-failure.json`;
  - `claude-green-result.json`, `codex-red-events.jsonl`, `codex-red-last-message.txt`;
  - `item-002-rounds-and-sha.md`, `item-901-readme-word.md`;
  - `brief-red.md`, `brief-green.md`;
  - `shipcraft.toml` (`test_globs = ["crates/*/tests/**"]`);
  - `status.txt`, `status-open-lock.txt`;
  - `lock-open.json`, `lock-closed.json`;
  - `red-stdout.txt`, `red-stderr.txt`.

## Frozen interface

Additions only. Everything items 001 to 013 froze stays as it is, including:
- `run_pr`, `run_item`, `run_journaled`, `run_resumable` and `resume_at`;
- `PrPorts`, `JournalPorts` and `ResumePorts`;
- `ItemRun`, `Item`, `Caps`, `Rounds` and `Report`;
- `PhasePrompt` and `MechanicalPrompt`;
- the journal row types' existing methods;
- `interrupted_refusal` and `interrupted_pr_refusal`.

`Phase` gains a variant. It is `#[non_exhaustive]`.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::path::Path;
use std::time::Duration;

pub enum Phase {
    Red,
    Green,
    /// A fix session after a CI failure or a Blocking review (item 015). `name` is "fix",
    /// and `parse("fix")` gives it.
    Fix,
}

/// Why a fix round started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FixReason {
    Ci,
    Review,
}
impl FixReason {
    /// "ci" or "review".
    pub fn name(self) -> &'static str;
    /// The inverse of `name`; any other text is `None`.
    pub fn parse(name: &str) -> Option<FixReason>;
}

impl AttemptStart {
    /// A fix attempt's reason and the head CI or review judged (item 015 choice 12).
    pub fn with_fix(self, reason: FixReason, head: Sha) -> AttemptStart;
    pub fn fix(&self) -> Option<(FixReason, Sha)>;
}
impl AttemptEnd {
    /// HEAD after a fix that orq judged good.
    pub fn with_fix_commit(self, commit: Sha) -> AttemptEnd;
    pub fn fix_commit(&self) -> Option<Sha>;
}

/// Shipcraft's record of a CI run that did not pass at the judged head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiRecord { /* private fields */ }
impl CiRecord {
    /// `code` and `reason` as the record holds them (empty when missing); `log`: the path of
    /// Shipcraft's CI log, as shown.
    pub fn new(code: &str, reason: &str, failed: &[&str], log: &str) -> CiRecord;
    pub fn code(&self) -> &str;
    pub fn reason(&self) -> &str;
    /// The failing case names, in the record's order.
    pub fn failed(&self) -> &[String];
    pub fn log(&self) -> &str;
}

/// Port: what a fix round reads of Shipcraft. Never gains a required method.
pub trait ShipcraftFix {
    /// The last CI row of `<common_dir>/shipcraft/runs.jsonl` on `branch`, when it is a run at
    /// `head` that did not pass and `<git_dir>/shipcraft/output/ci.log` exists and is not newer than the row's
    /// `at` + 2 s; else `Ok(None)`.
    fn ci_record(
        &self,
        git_dir: &Path,
        common_dir: &Path,
        branch: &str,
        head: &Sha,
    ) -> Result<Option<CiRecord>, ToolError>;
    /// The paths of `paths`, in their order, that `.shipcraft.toml`'s `test_globs` match or
    /// that equal a token of its `test_command` or `check`. `&[]` checks the config only.
    fn protected(&self, paths: &[String]) -> Result<Vec<String>, ToolError>;
}

/// Port: the review comment a fix round reads. Never gains a required method. Never writes.
pub trait ReviewNotes {
    /// The newest comment on PR `number` that this account posted and that Shipcraft's
    /// review wrote with `CHANGES REQUESTED at <head>`; `Ok(None)` when there is none.
    fn blocking_review(&self, number: u64, head: &Sha) -> Result<Option<String>, ToolError>;
}

/// Port: what changed since a commit. Never gains a required method.
pub trait VcsRange {
    /// Every path that differs between `from` and HEAD, both sides of a rename; sorted.
    fn changed_from(&self, from: &Sha) -> Result<Vec<String>, ToolError>;
}

/// What a fix session is given: the judged head, the status and the evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixEvidence { /* private fields */ }
impl FixEvidence {
    pub fn ci(head: Sha, status: &CommitStatus, record: &CiRecord) -> FixEvidence;
    /// `comment`: the review comment as `ReviewNotes` returned it.
    pub fn review(head: Sha, status: &CommitStatus, url: &str, comment: &str) -> FixEvidence;
    pub fn reason(&self) -> FixReason;
    pub fn head(&self) -> Sha;
}

/// The prompt of a fix session, exactly the lines under Behavior. Pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixPrompt { /* private fields */ }
impl FixPrompt {
    /// `item_path`: the item file, as the caller shows it. `round` of `cap`. No brief. The
    /// interface block comes from `item`.
    pub fn new(item: &ItemSpec, item_path: &str, evidence: &FixEvidence, round: u8, cap: u8) -> FixPrompt;
    /// The text of `.shipcraft/briefs/green.md`, embedded on the behavior lane.
    pub fn with_brief(self, brief: &str) -> FixPrompt;
}
impl std::fmt::Display for FixPrompt {}

/// The ports `run_with_fixes` uses: `run_resumable`'s and the three above. Never gains a
/// required argument.
pub struct FixPorts<'a> { /* private fields */ }
impl<'a> FixPorts<'a> {
    pub fn new(
        resume: &'a ResumePorts<'a>,
        shipcraft: &'a dyn ShipcraftFix,
        notes: &'a dyn ReviewNotes,
        range: &'a dyn VcsRange,
    ) -> FixPorts<'a>;
}

/// `orq run` without `--dry-run`: `run_resumable`, with a fix session for a CI failure or a
/// Blocking review, up to the caps 2 and 2, in the order under Behavior.
pub fn run_with_fixes(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &FixPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;

/// The refusal `orq run` writes when a signal interrupts a fix round (item 015 choice 16).
/// `pr`: the PR's number and url. `head`: the head the round judged. `session`: the session
/// the watcher stopped, as `AgentCli::stop_session` returns it. Pure.
pub fn interrupted_fix_refusal(
    signal: &str,
    branch: &str,
    pr: (u64, &str),
    head: &Sha,
    session: Option<(Phase, &str)>,
) -> Refusal;
```

The other crates:
- `orq-adapter-shipcraft`: `impl orq_core::ShipcraftFix for ShipcraftCli {}`; it gains `serde_json = "1"`.
- `orq-adapter-github`: `impl orq_core::ReviewNotes for GhCli {}`.
- `orq-adapter-git`: `impl orq_core::VcsRange for GitCli {}`.
- `orq-adapter-journal`: no new public item.
- `orq-cli`: its interface does not change (`orq run <project> <item> [--dry-run]`, `orq --version`, the usage line and spec-04's exit codes). It gains the new lines and refusals under Behavior.

No new crate. `architecture/blueprint.toml` does not change. `Cargo.lock` gains `serde_json` under `orq-adapter-shipcraft`. The PR names ADR-003 (and this item's reading of it, Status), ADR-004, ADR-007 and ADR-009.

The RED's stubs:
- `Phase::Fix`, with `name` `"fix"` and `parse` unchanged (so `"fix"` is still `None`);
- `FixReason::name` gives the right names, and `parse` returns `None`;
- `with_fix` and `with_fix_commit` return `self` unchanged, and the getters return `None`;
- `CiRecord` and `FixEvidence` hold what they are given (`reason` and `head` come from the constructor used);
- `FixPrompt` displays `stub`;
- `FixPorts::new` holds its ports;
- `run_with_fixes` and `interrupted_fix_refusal` return `Refusal::new("orq", "stub", "stub", "stub")`;
- `ci_record` returns `Ok(None)`, `protected` `Ok(vec![])`, `blocking_review` `Ok(None)` and `changed_from` `Ok(vec![])`, each running nothing.

`orq-cli` keeps calling `run_resumable` until the GREEN.

Tests live in new files:
- `crates/orq-core/tests/fix_prompt.rs` and `crates/orq-core/tests/fix_types.rs` (pure);
- `crates/orq-core/tests/run_with_fixes.rs` (in-memory fakes, no process);
- `crates/orq-adapter-journal/tests/journal_fix.rs`;
- `crates/orq-adapter-shipcraft/tests/shipcraft_fix.rs`;
- `crates/orq-adapter-github/tests/gh_review.rs`;
- `crates/orq-adapter-git/tests/git_range.rs`;
- `crates/orq-adapter-agent/tests/session_fix.rs`;
- `crates/orq-cli/tests/run_fix.rs` (the `orq` binary with a real temporary repository and fakes).

The one locked file this item changes is `crates/orq-cli/tests/run_pr.rs`, for criterion 27 only. No test runs a real codex, claude, Shipcraft or gh, or reaches the network or GitHub.

How the temporary repositories and the fakes are built: exactly item 006's section of that name, with items 007 to 013's additions, plus these. A case that breaks it is a wrong test, whatever it asserts.

- `crates/orq-core/tests/run_with_fixes.rs` copies the eleven-port fake, `JournalFake` and the probe fake of the locked `crates/orq-core/tests/run_resumable.rs`, with these changes only:
  - `heads`, `pr_end`, `statuses` and `views` become queues popped per call. Each default is today's value repeated; `heads` repeats its last entry.
  - `contains` drops its assert on `R`, logs `contains:<commit>`, and pops a queue whose default is `true` repeated.
  - `statuses` drops its assert on `H` and logs `statuses:<sha>`.
  - `brief(Green)` pops a queue whose default is `Some(GREEN_BRIEF)` repeated.
  - `commits` pops a queue whose default is `Ok(())` repeated.
  - `run` pops its queue of session ends, as today, and records each `SessionRequest`.
  - For each fix session, the case pushes one more entry onto `branches` (the item's branch) and onto `dirty` (`[]`), unless it says otherwise.
  - Three fakes record each call into the same ordered log and pop their queues of results:
    - a `ShipcraftFix` fake: `ci_record:<git dir>:<common dir>:<branch>:<head>` and `protected:<paths joined by ,>` (`protected:` for `&[]`; default `Ok(vec![])` repeated);
    - a `ReviewNotes` fake: `review:<n>:<head>`;
    - a `VcsRange` fake: `changed_from:<sha>`.
  - Unless a criterion gives its own queue, each fix round pops these entries:
    - `ci_record` `Ok(Some(REC))` (a CI round) or `review` `Ok(Some(CMT))` (a review round);
    - `changed_from` `["crates/demo/src/fix.rs"]`;
    - the fix session's end `Ok(SessionEnd::new(Some(0), false))`;
    - `heads` moves to `F1` after the session;
    - `lookup` gains `Ok(Some(<open PR at F1>))`;
    - `views` is `[merged at F1 with M]`.

    Criteria 13, 14 and 16 use these defaults. An empty queue past its defaults still panics with "unexpected extra port call".
  - The log holds the progress lines too (the progress closure calls `f.call`). A call list "without progress" drops the lines that start `orq: `.
  - `JournalFake` is unchanged. Its `now` logs `journal:now`, and core calls it right before each append, so each `journal:append:<n>` (`<n>` the row's index) follows one `journal:now`. No new log call.
  - "The twin" is a second set of fakes built the same way and given to `run_resumable`.
  - `F1` is forty `f`s and `F2` forty `e`s (fix commits). `N` is forty `c`s. `H`, `M`, `U`, `L` (`LOCK`), `R`, `C` (the Shipcraft refusal text), `GIT_DIR` (`/work/project/.git/worktrees/wt`) and `COMMON` (`/work/project/.git`) are `run_resumable.rs`'s.
- The process test files reuse the locked helpers unchanged: `crates/orq-cli/tests/fixtures/run_support.rs`, `crates/orq-adapter-shipcraft/tests/fixtures/run_support.rs`, `crates/orq-adapter-github/tests/fixtures/run_support.rs`, `crates/orq-adapter-git/tests/fixtures/run_support.rs` and `crates/orq-adapter-agent/tests/fixtures/support.rs`, as the files of items 009 to 013 do.
- `crates/orq-cli/tests/run_fix.rs` copies the private helpers it needs from the locked `crates/orq-cli/tests/run_resume.rs`: its `behavior` and `mechanical` modules, `Guard`, `pid_at`, `kill` and `read_rows`. They stay unchanged except for what each criterion says of its fakes.
  - The child's `PATH` is exactly `<case root>/bin:<case root>/tools`.
  - Item 010's `GH_*` and `GITHUB_*` are removed, and so is every `GIT_*`. `TMPDIR` is `<case root>/tmp`.
  - Every fake keeps item 006's rules: it compares `pwd -P` with the project before it writes, records its call, and exits 97 on a call the case does not expect.
- A fake that answers differently on a later call counts its earlier calls from its own record (`/usr/bin/wc -l`), as item 009's `gh` fake counts its views.
- The fake `gh`:
  - It counts `pr view … --json number,…` calls in `gh.views` and status reads in `gh.statuses`.
  - It replaces the captured head id with `git rev-parse HEAD` in every view and status sample it prints, as item 009 says.
  - For `pr view 13 --json comments` it appends `comments` to `gh.comments` and prints `pr-comments-14.json`, with `75c47c9c3e5d5b2a5c73c5b8edf799d552dfd416` replaced by `git rev-parse HEAD`.
  - A criterion that lists views gives each view's expected `$3`: the branch for `pull_request(<branch>)`, and `13` for the wait's `pull_request_number(13)`.
- The fake `shipcraft` `pr` counts its calls from the lines `pr` in `shipcraft.calls`. On its k-th call it prints the case's k-th sample and exits as the criterion says.
  - A sample that ends in Shipcraft's refusal is printed without its last three lines on stdout, and with those three lines on stderr.
  - When the sample is a CI failure, the fake first runs `/bin/mkdir -p <P>/.git/shipcraft/output` and writes `<P>/.git/shipcraft/output/ci.log` as exactly `test t::a printed SECRET_TOKEN=abc123` and a newline. Then it appends `runs-ci-row-made.jsonl`'s row, with `<HEAD>` replaced by `git rev-parse HEAD` and `<AT>` replaced by `$(/bin/date +%s)`, written after ci.log, to `<P>/.git/shipcraft/runs.jsonl`. Those are the real files the real `ShipcraftCli` reads.
- The fake `claude`, on a run whose prompt starts `You are the FIX session`, records the prompt to `claude.fix-prompt.<k>` and then does what the criterion says. It ends with `/bin/cat claude-green-result.json`, so the row's tokens and cost are claude's. On any other run it is item 009's GREEN.
- A fake whose ready file a test signals on first waits for `<P>/.git/orq/session.json` to be non-empty, as item 013's rules say. The test stops any sleep a fake left (through `Guard`).

## Acceptance criteria (countable)

In `orq-core`, pure (`crates/orq-core/tests/fix_prompt.rs`):
- `I` is `ItemSpec::new("002", "A title", Lane::Behavior, Some("fn x();"))`;
- `P` is `docs/items/item-002-rounds-and-sha.md`;
- `H` is forty `b`s;
- `U` is item 009's url;
- `REC1` is `CiRecord::new("suite-red", "the suite fails at HEAD and there is no open cycle", &["t::a", "t::b"], "/w/.git/shipcraft/output/ci.log")`.

1. The CI prompt. `FixPrompt::new(&I, P, &FixEvidence::ci(H, &CommitStatus::new("shipcraft/ci", Failure, "on this machine: shipcraft ci failed (exit code 1)"), &REC1), 1, 2).with_brief("# brief\nline\n\n").to_string()` is exactly the text under Behavior with:
   - `<Reason>` `CI`, `<reason>` `ci`, round 1 of 2;
   - the brief `# brief\nline`, followed by the line `This is a fix after the lock closed: …` with `H`;
   - the interface block holding `fn x();` between its two marker lines;
   - the evidence block `shipcraft/ci is failure at H: on this machine: shipcraft ci failed (exit code 1)`, `Failing cases in Shipcraft's run record: t::a, t::b`, `Shipcraft's CI log: /w/.git/shipcraft/output/ci.log (read it there; orq does not copy it)`.

   Boundaries:
   - an empty failing list gives `none named`;
   - 22 cases `c1` to `c22` give `c1, …, c20, and 2 more`;
   - a case name `a\u{1b}b` gives `ab`;
   - a case name of 300 `x`s is cut to 200;
   - state `Error` gives `shipcraft/ci is error at H: …`;
   - a description `a\nb\u{1b}` gives `ab`;
   - `I` with no interface gives `No frozen interface in the item file.`
2. The review prompt. The evidence is `FixEvidence::review(H, &CommitStatus::new("shipcraft/review", Failure, "on this machine: CHANGES REQUESTED, Blocking 1 (codex)"), U, "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at H\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n")`.
   - For a mechanical item `ItemSpec::new("901", "Fix a word", Lane::Mechanical, None)` with no brief, the prompt is exactly the text under Behavior with:
     - `<Reason>` `the review`;
     - the no-brief line;
     - `No frozen interface: the mechanical lane changes no behavior.`;
     - the review block (the comment with its trailing newline removed).
   - `reason()` is `Review` and `head()` is `H`.

   Boundaries:
   - a comment holding `a\u{7}b\tc\r\n` keeps `ab\tc` and the newline (the `\r` is dropped);
   - a comment of 40,000 ASCII bytes is cut to its first 32,768 bytes, and the line `(cut at 32768 bytes; the whole review is on U)` comes right before `----- end of the review -----`;
   - a comment of 32,767 `a`s then `é` (two bytes, crossing 32,768) is cut before `é`;
   - a comment of exactly 32,768 bytes is not cut;
   - 32,768 `a`s then `\n` is not cut (trailing newlines go first).

In `orq-core`, pure (`crates/orq-core/tests/fix_types.rs`), with `H`, `U` and `P` as above, `F1` forty `f`s, `L` `.shipcraft/locks/66a3beb6a1da.json` and `T` any timestamp:

3. The types.
   - `Phase::Fix.name()` is `fix`. `Phase::parse("fix")` is `Some(Fix)`. `parse("red")` and `parse("green")` work as before. `parse("Fix")` and `parse("fixes")` are `None`.
   - `FixReason::Ci.name()` is `ci` and `Review.name()` is `review`. `parse` is their inverse. `parse("CI")` and `parse("")` are `None`.
   - `AttemptStart::new(..).fix()` is `None`. `.with_fix(Review, H).fix()` is `Some((Review, H))`, and its `lock()`, `red_commit()` and `role()` are unchanged.
   - `AttemptEnd::new(..).fix_commit()` is `None`. `.with_fix_commit(F1).fix_commit()` is `Some(F1)`. `AttemptEnd::interrupted(&<a start with with_fix>, T).fix_commit()` is `None`.
   - `CiRecord::new("suite-red", "r", &["a"], "/l")` has `code()` `suite-red`, `reason()` `r`, `failed()` `["a"]` and `log()` `/l`.
4. `interrupted_fix_refusal("SIGINT", "item/002-rounds-and-sha", (13, U), &H, Some((Phase::Fix, "claude"))).to_string()` is exactly these lines joined by `\n`:
   - `orq refused: orq run was interrupted`;
   - `Why: orq got SIGINT during the fix session (claude) for PR #13 and stopped that session's process group`;
   - the Next line under Behavior, with `13`, `U`, `H` and the branch.

   With `None` and `SIGTERM`, the Why line is `Why: orq got SIGTERM during a fix round for PR #13, while no agent session ran`, with the same Next line.

In `orq-core` (`crates/orq-core/tests/run_with_fixes.rs`), with the fakes above and `run_resumable.rs`'s defaults: 3 s, 30 s, the mechanical item 901 and the behavior item 002 of `behavior(0)`, and the probe `Ok(None)`. The shorthands:
- "CI fails at `X`": the statuses queue's next entry is `shipcraft/ci` `Failure` `on this machine: shipcraft ci failed (exit code 1)`.
- "Review fails at `X`": `shipcraft/ci` success and `shipcraft/review` `Failure` `on this machine: CHANGES REQUESTED, Blocking 1 (codex)`.
- "Good": item 009's two successes.
- `REC` is `CiRecord::new("suite-red", "the suite fails at HEAD and there is no open cycle", &["t::a"], "/work/project/.git/worktrees/wt/shipcraft/output/ci.log")`.
- `CMT` is the review comment of criterion 2.
- "The fix Next line" is the one under Behavior with the case's head, branch and 13.

5. Without a round, it is `run_resumable`.
   - For the mechanical item and for `behavior(0)`, fresh and approved: `run_with_fixes` and the twin `run_resumable` give equal results, equal progress, equal logs of every port (the probe and journal calls included) and equal rows. There is no call to the three new ports.
   - The same for item 013's resume at `pr` with an open PR at `H` and good statuses (item 013 criterion 11's second sub-case).
   - The same for item 013's dirty-tree refusal (criterion 12's first sub-case): equal refusals, equal logs, and no `history.head()` beyond the twin's.
6. A CI round, behavior lane. `behavior(0)`, fresh, with:
   - `pr_end` `[Ok, Ok]`;
   - statuses: CI fails at `H`, then good;
   - `heads` the default `[R, H, H]`, then `F1` repeated;
   - `ci_record` `[Ok(Some(REC))]`;
   - `changed_from` `[["crates/demo/src/fix.rs"]]`;
   - `lookup` `[Ok(Some(<open PR at H>)), Ok(Some(<open PR at F1>))]`;
   - `views` `[merged at F1 with M]`;
   - sessions: `behavior(0)`'s two (RED, GREEN), then `Ok(SessionEnd::new(Some(0), false))` for the fix.

   Expected:
   - The result is `Ok`, with head `F1` and merge commit `M`.
   - Progress is the twin's lines up to `orq: pr #13 U at H`, then exactly:
     - `orq: ci failed at H: on this machine: shipcraft ci failed (exit code 1) (round 1 of 2)`;
     - `orq: fix started: claude (ci round 1 of 2) at H`;
     - `orq: fix ended: exit 0`;
     - `orq: fix committed at F1`;
     - `orq: shipcraft pr started: feat: item 002, A title`;
     - `orq: shipcraft pr ended: exit 0`;
     - `orq: pr #13 U at F1`;
     - `orq: ci passed at F1: on this machine: CI passed`;
     - `orq: review approved at F1: …`;
     - the waiting line;
     - `orq: merged M`;
     - `orq: done: item 002`.
   - The log after the first `statuses:H`, without progress, is exactly: `ci_record:GIT_DIR:COMMON:item/002-rounds-and-sha:H`, `brief:Green`, `protected:`, `journal:now`, `journal:append:4`, `run`, `current_branch`, `head`, `contains:H`, `changed_paths`, `changed_from:H`, `protected:crates/demo/src/fix.rs`, `journal:now`, `journal:append:5`, `head`, `pr`, `pull_request`, `statuses:F1`, `pull_request_number` (merged at once: no `sleep`), then `journal:release`.
   - The third request has role `claude`, `Phase::Fix`, root `/work/project`, 3 s and `session_dir` `Some(GIT_DIR)`. Its prompt equals `FixPrompt::new(<item 002>, <its path>, &FixEvidence::ci(H, <that status>, &REC), 1, 2).with_brief(GREEN_BRIEF).to_string()`.
   - The rows appended after the twin's four are exactly `Start(AttemptStart::new((002, Fix, 1), claude, t(k), "none").with_lock(L).with_fix(Ci, H))` and `End(AttemptEnd::new((002, Fix, 1), t(k+1), Ok).with_session(<its end>).with_fix_commit(F1))`. `t(k)` and `t(k+1)` are the wall clock's next two times after the twin's last row; the RED reads `run_resumable.rs`'s fresh rows first.
   - `pr` is called twice with the same title and body.
   - There is no `stage_all` or `commit` after the GREEN's.
7. A review round, Shipcraft refused, behavior lane. As criterion 6, with these changes:
   - `pr_end` `[Err(refused()), Ok]`;
   - statuses: review fails at `H`, then good;
   - `review` `[Ok(Some(CMT))]`;
   - no `ci_record` call.

   Expected:
   - Progress after `orq: ci passed at H: on this machine: CI passed` is `orq: shipcraft pr refused:`, the three `orq: > ` lines of `C`, `orq: review requested changes at H: on this machine: CHANGES REQUESTED, Blocking 1 (codex) (round 1 of 2)` and `orq: fix started: claude (review round 1 of 2) at H`. From `orq: fix ended: exit 0` on, it is as criterion 6.
   - The call `review:13:H` comes right after the first `statuses:H` and before `brief:Green`.
   - The prompt is `FixPrompt` with `FixEvidence::review(H, <that status>, U, CMT)`.
   - The start row has `with_fix(Review, H)`.
8. The caps. Behavior lane, each with `Ok` `pr` ends and the queues the sub-case needs:
    - CI fails at `H`, the fix goes to `F1`, CI fails at `F1`:
      - exactly the CI cap refusal with `<id>` `002`, `<n>` 13, state `failure`, `<head>` `F1` and the description;
      - one fix session;
      - `ci_record` called once;
      - the rows hold one fix attempt (start and `ok` end);
      - progress ends with `orq: ci failed at F1: … (round 2 of 2)`;
      - `release` comes last.
    - Review fails at `H`, the fix goes to `F1`, CI fails at `F1` (round 1 of 2: the pass at `H` reset the count), the fix goes to `F2`, review fails at `F2`:
      - exactly the review cap refusal with `<head>` `F2`;
      - three `pr` calls;
      - two fix sessions (reasons `review`, then `ci`), attempts 1 and 2;
      - the log holds `ci_record:GIT_DIR:COMMON:item/002-rounds-and-sha:F1` and `changed_from:F1`;
      - progress holds, in order, `orq: review requested changes at H: … (round 1 of 2)`, `orq: ci failed at F1: … (round 1 of 2)` and `orq: review requested changes at F2: … (round 2 of 2)`.
    - `shipcraft/ci` `Error` `on this machine: CI refused (shipcraft pr output says why)` at `H`:
      - with `ci_record` `[Ok(Some(REC))]`: a CI round (round 1 of 2, and the line shows `CI refused …`);
      - with `[Ok(None)]`, and with `[Ok(Some(CiRecord::new("no-report", "x", &[], <path>)))]`: exactly item 009's refusal (ce), with no session and no `orq: ci failed` line in progress.
    - `shipcraft/review` `Error` at `H`: exactly item 009's refusal (re), and no `review:` call.
9. The evidence is missing or refused. Each sub-case is on the behavior lane, with `run` called twice (the RED and the GREEN), no fix row, and `release` last.
   - CI fails at `H`, `ci_record` `[Ok(None)]`: exactly the "no CI record" refusal.
   - CI fails at `H`, `ci_record` `[Ok(Some(CiRecord::new("no-report", "suite . did not write the JUnit report", &[], <path>)))]`: exactly the "Shipcraft's CI refused" refusal, with `(no-report)` and that Why.
   - Review fails at `H`, `review` `[Ok(None)]`: exactly the "no review comment" refusal.
   - `ci_record` `[Err(Failed { what: "shipcraft runs", detail: "cannot read X: boom" })]`: `orq refused: shipcraft runs failed`, `Why: cannot read X: boom`, and item 009 choice 11's Next line.
   - `brief(Green)` `[Some(GREEN_BRIEF), None]` after a good `ci_record`: exactly the "no GREEN brief" refusal.
   - `protected` `[Err(Failed { what: "shipcraft config", detail: "no test_globs" })]` for the `protected:` call: `orq refused: shipcraft config failed`, `Why: no test_globs`, and item 009 choice 11's Next line.
10. The session ends badly. A CI round as in criterion 6, each sub-case with its own fix session end:
    - `Ok(SessionEnd::new(Some(1), false).with_final_message("cannot\nfix"))`: exactly the "did not end cleanly" refusal with `claude, exit 1` and the fix Next line with `H`. Progress ends `orq: fix ended: exit 1`, `orq: fix final message:`, `orq: > cannot`, `orq: > fix`.
    - `Ok(SessionEnd::new(None, true))`: the same refusal with `(claude, timed out after 3 s)`.
    - `Err(Missing { program: "claude" })`: `orq refused: claude is not installed or not on PATH`, `Why: orq run starts claude and could not find it`, and the fix Next line. There is no `fix ended` line.
    - `Ok(SessionEnd::new(Some(0), false).with_final_message("needs a test"))`, with a clean tree and HEAD still `H`: exactly the "changed nothing" refusal. The row ends `refused`.

    In the first three sub-cases the fix row ends `failed` (exit 1, timed out, or not started) as item 012's close says, with no `fix_commit`. No sub-case calls `pr` a second time.
11. Files left by the session. A CI round as in criterion 6:
    - `heads` `[R, H, H, H, F1, …]`, the fix's `dirty` entry `["crates/demo/src/fix.rs"]`, `protected` default:
      - the log after `run` is `current_branch`, `head`, `changed_paths`, `protected:crates/demo/src/fix.rs`, `stage_all`, `commit:fix: ci round 1 for item 002`, `head`, `changed_from:H`, `protected:…`, and so on;
      - progress holds `orq: commit: fix: ci round 1 for item 002` before `orq: fix committed at F1`.
    - The fix's `dirty` entry `["crates/demo/tests/red case.rs", "src/x.rs"]` and `protected` `[Ok([]), Ok(["crates/demo/tests/red case.rs"])]`:
      - exactly the "protected paths" refusal naming `crates/demo/tests/red case.rs`, with `(left in the tree)`;
      - no `stage_all`, no `commit`, and no `head` after the `changed_paths`.
    - The fix's `dirty` entry `[".shipcraft.toml"]` with `protected` default: the same refusal naming `.shipcraft.toml` (core's rule).
    - `heads` `[R, H, H, F1]` and the fix's `dirty` entry `["notes.txt"]`: exactly the "partial fix" refusal with `1 changed path(s)`, and no `stage_all`.
12. Commits checked. A CI round as in criterion 6, with `pr` called once in every sub-case:
    - `changed_from` `[[".shipcraft/locks/b.json", "crates/demo/src/fix.rs"]]`, `protected` default: exactly the "protected paths" refusal naming `.shipcraft/locks/b.json` with `(committed after H)` (core's rule). The fix row ends `refused`.
    - `changed_from` `[["crates/demo/tests/a.rs", "src/y.rs"]]`, `protected` `[Ok([]), Ok(["crates/demo/tests/a.rs"])]`: the same refusal naming `crates/demo/tests/a.rs`.
    - `contains` `[true, false]`: exactly the "rewrote" refusal with `F1`.
    - The fix's `branches` entry `other`: exactly the "left the branch" refusal with `other`. There is no `head` call after `current_branch`, and the row ends `refused`.
    - `changed_from` `[[]]`: exactly the "commits change nothing" refusal.
13. The mechanical lane. The mechanical item, fresh: CI fails at `H`, the fix goes to `F1`, then good. Expected:
    - `Ok`;
    - no `brief` call;
    - the prompt is `FixPrompt::new(<item 901>, <its path>, &FixEvidence::ci(H, …, &REC), 1, 2)` with no brief;
    - the fix start row has no lock;
    - `pr` is called twice with item 010's title and body.
14. Rounds from the journal on resume. The resumed `pr` facts for item 002 come from item 013:
    - `branches [B]`, `dirty [[]]`, `committed [[L, T, crates/demo/src/green.rs]]`, `status [B none, B none]`, `heads [H, …]`, `head_paths [L]`;
    - `lookup [Ok(Some(<open PR at H>))]`;
    - CI fails at `H`.

    Each sub-case runs on its own fakes, built the same way. The sub-cases, by the rows `open` returns:
    - (a) `[s(002, Red, 1), e(…, Ok), s(002, Green, 1), e(…, Ok)]`: a CI round 1 of 2, attempt `(002, Fix, 1)`. The fix session's end is `Err(Missing { program: "claude" })`. The asserts are the appended start row (key, `with_lock(L)`, `with_fix(Ci, H)`), its `failed` end, and the Missing refusal.
    - (b) (a)'s rows plus `Start((002, Fix, 1), claude, …).with_lock(L).with_fix(Ci, H)` with no end:
      - the journal line `orq: journal: fix attempt 1 of item 002 was left open; recorded as interrupted`;
      - then `orq: ci failed at H: … (round 1 of 2)`;
      - attempt `(002, Fix, 2)`, ending as in (a).
    - (c) (a)'s rows plus a fix start `with_fix(Ci, N)` and its `ok` end `with_fix_commit(H)`:
      - the CI cap refusal at `H`, no session and no row appended;
      - a second run on fakes built the same way, whose journal holds the same rows, gives the same refusal, no row and no `run` call.
    - (d) (a)'s rows, then a fix start `with_fix(Ci, N)` and its `refused` end, then `s(002, Green, 2)` and its `ok` end (the item started over): round 1 of 2. The older fix row comes before the last green start.
    - (e) (a)'s rows plus a fix start `with_fix(Ci, N)` with a `refused` end: the CI cap refusal at `H`, no session and no row.
    - (f) (a)'s rows plus a fix start `with_fix(Review, N)` with an `ok` end `with_fix_commit(H)`, where review fails at `H` (not CI): the review cap refusal at `H`.
    - (g) (a)'s rows plus a fix start of item 901 `with_fix(Ci, N)` and its `ok` end: round 1 of 2.
    - (h) Fresh (`behavior(0)`), with the read rows `s(002, Green, 1)`, `e(ok)`, `s(002, Fix, 1).with_fix(Ci, N)`, `e(ok)`, and CI failing at `H` after the GREEN: round 1 of 2, attempt `(002, Fix, 2)`.
15. A second session at the same head. Item 013's resumed `pr` facts as in criterion 14:
    - (a)'s rows plus a fix start `with_fix(Ci, H)` and its `refused` end, with CI failing at `H`:
      - exactly `orq refused: fix attempt 1 of item 002 already ended refused at H`, `Why: orq starts another fix session for the same failure only after a person changed something`, and `Next: fix it by hand on item/002-rounds-and-sha, or start a review round as AGENTS.md says (a new RED, then a GREEN), then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13`;
      - no `ci_record` call, no `run` call, no row, and `release` last.
    - The same with a `failed` end: `already ended failed at H`.
    - With a fix start `with_fix(Review, H)` and a `refused` end, where review fails at `H`: the same refusal, and no `review:` call.
16. Resume after a fix commit. Item 002 on `B`, with:
    - `dirty [[]]`;
    - `committed [[L, T, crates/demo/src/green.rs, crates/demo/src/fix.rs]]`;
    - `status [B none, B none]`;
    - `head_paths` `[crates/demo/src/fix.rs]`;
    - rows: RED and GREEN `ok`, then `Start((002, Fix, 1), …).with_lock(L).with_fix(Review, H)` and its `ok` end `with_fix_commit(F1)`;
    - `heads [F1, …]`.

    The sub-cases:
    - `lookup [Ok(Some(<open PR at H>)), Ok(Some(<open PR at F1>))]`, good statuses at `F1`, merged:
      - progress is `orq: item 002: A title`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: shipcraft pr started: …`, …, `orq: done: item 002`;
      - `pr` is called once;
      - the `ItemRun`'s lock is `L`;
      - `head` is read right after `changed_by_head` and before the item line.
    - `lookup [Ok(Some(<open PR at F1>))]`, good statuses: no `pr` call, and `orq: pr #13 U at F1` follows the resume line.
    - Rows without the `ok` end (the fix row left open): the journal line for `fix attempt 1`, then exactly item 013's "commits after lock closed" refusal (rule d2) for `L`. There is no `head` call after the facts beyond the twin's.
    - The rows plus `Start((002, Fix, 2), …).with_lock(L).with_fix(Ci, F1)` and its `refused` end, with `lookup [Ok(Some(<open PR at F1>))]` and good statuses at `F1`: it resumes at `pr`, judges `F1` and reaches `orq: done: item 002`, with no rule (d2) refusal.
    - The rows plus `Start((002, Fix, 2), …).with_lock(L).with_fix(Ci, F1)` with no end, `lookup [Ok(Some(<open PR at F1>))]`, and CI failing at `F1`:
      - the journal line for `fix attempt 2`, the resume at `pr`, and `orq: ci failed at F1: … (round 1 of 2)` (the review row at `H` is replayed, and the interrupted attempt at `F1` repeats its round);
      - attempt `(002, Fix, 3)`, whose session ends with `Err(Missing { program: "claude" })`.
    - The first sub-case's rows and `lookup`, with `dirty [["crates/demo/tests/red case.rs"]]`: exactly item 013's dirty-tree refusal (its criterion 12, first sub-case) for `item/002-rounds-and-sha`. There is no `head` call after the facts beyond the twin's, and no `pr` call.
    - The same rows with `status [B L, B L]` (an open lock) and a clean tree: no `head` call after the facts beyond the twin's, and the run ends as `resume_at` decides for those facts (the twin's result).
    - Mechanical item 901 on its branch, with:
      - rows: green `ok`, then `Start((901, Fix, 1), …).with_fix(Ci, H)` and its `ok` end `with_fix_commit(F1)`;
      - `heads [F1, …]`;
      - `lookup [Ok(Some(<open PR at H>)), Ok(Some(<open PR at F1>))]`, good statuses at `F1`, merged.

      Expected: `head` is read right after `status` and before the item line, `pr` is called once, and the run reaches `orq: done: item 901`.

In `orq-adapter-journal` (`crates/orq-adapter-journal/tests/journal_fix.rs`), in a folder under `CARGO_TARGET_TMPDIR` as item 012's cases:

17. Appending and reading fix rows.
    - The test appends `Start(AttemptStart::new((002, Fix, 1), <claude>, T1, "none").with_lock(L).with_fix(Ci, H))`, then `End(AttemptEnd::new((002, Fix, 1), T2, Ok).with_fix_commit(F1))`, then item 012 criterion 10's `S1`.
    - The three lines parse as exactly:
      - item 012's start object with `"phase":"fix"`, `"lock":L` and `"reason":"ci","head":H`;
      - item 012's end object with `"result":"ok"` and `"fix_commit":F1`;
      - `S1`'s object, with no `reason`, `head` or `fix_commit` key.
    - A new `open` returns the three rows equal to what was appended.
    - Lines written by the test:
      - a `fix` start row without `reason`, one with `"reason":"lint"`, one with `"head":"zz"`, and an end row with `"fix_commit":"zz"` are skipped lines;
      - an end row with `"fix_commit":null` is read, with `fix_commit()` `None`.

In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_fix.rs`), in a project folder with `.shipcraft.toml` written by the test, and the case's folders `GD` (git dir) and `CD` (common dir). `BR` is `item/002-rounds-and-sha`:

18. `ci_record`. The program is never run (a missing program path is given). With `CD/shipcraft/runs.jsonl` = `runs-ci-failed.jsonl` and `GD/shipcraft/output/ci.log` a file. The test sets `GD/shipcraft/output/ci.log`'s modification time to the `at` of the row at `B` (`File::set_modified`) unless a sub-case says otherwise:
    - `ci_record(GD, CD, BR, B)` is `Some(CiRecord::new("suite-red", "the suite fails at HEAD and there is no open cycle", &["t::a", "t::b"], "<GD>/shipcraft/output/ci.log"))`. The later row of `item/901-readme-word` does not change it.
    - `runs-ci-upper.jsonl` gives the same `Some`.
    - At commit `A`: `None`.
    - `ci_record(GD, CD, "item/901-readme-word", D)`: `None` (a passed row).
    - `runs-ci-passed.jsonl`: `None`.
    - `runs-ci-failed-then-passed.jsonl`: `None`.
    - `runs-ci-no-report.jsonl`: `Some` with code `no-report`, its reason and an empty failed list.
    - No `runs.jsonl`: `None`.
    - `ci.log` missing: `None`.
    - `ci.log`'s modification time at that `at` + 60: `None` (a later CI run of another branch wrote the log).
    - A line `not json` after the last CI row is passed over, and gives the same `Some`.
    - `runs.jsonl` a folder: `Failed { what: "shipcraft runs", detail }`, with `detail` starting `cannot read <CD>/shipcraft/runs.jsonl: `.
19. `protected`.
    - With `test_globs = ["crates/*/tests/**"]` and `test_command = "scripts/test-junit.sh {junit}"`, `protected` is given `crates/a/tests/ok.sh`, `crates/a/tests/sub/y.txt`, `crates/a/tests/.hidden`, `crates/a/b/tests/z.sh`, `crates/tests/w.sh`, `crates/a/testsx/v.sh`, `scripts/test-junit.sh`, `.shipcraft.toml`, `.shipcraft/locks/x.json`, `src/lib.rs`. The result is exactly the first three and `scripts/test-junit.sh` (fact 10's matches, plus the runner; core's own rule is not applied).
    - `test_globs = ["tests/**", "docs/*.md"]` with `test_command = "sh run-tests.sh {junit}"` and `check = "sh lint.sh"`: `tests/a`, `docs/a.md`, `run-tests.sh` and `lint.sh` match, and `docs/x/a.md` and `{junit}` do not.
    - `["crates/?/tests/**"]` and `["{a,b}/**"]`: `Failed { what: "shipcraft config", detail: "test glob <g> uses a pattern orq does not read" }`.
    - No `test_globs` key, and `test_globs = []`: `Failed { what: "shipcraft config", .. }`.
    - An empty list of paths gives `Ok(vec![])` when the config is good.

In `orq-adapter-github` (`crates/orq-adapter-github/tests/gh_review.rs`), with item 009's recording fake `gh` given by `with_program`:

20. `blocking_review`.
    - `(14, 75c47c9…)` with `pr-comments-14.json`:
      - `Some` of the first comment's body, exactly (control characters other than `\n` and `\t` dropped; the sample holds none);
      - the arguments are exactly `pr`, `view`, `14`, `--json`, `comments`.
    - `(14, da3d261…)` (an APPROVE): `None`.
    - With `pr-comments-made.json`:
      - at `75c47c9…`: `None`. The first entry has `viewerDidAuthor` false, and the third entry names forty `0`s;
      - at forty `0`s: `Some` of the fifth entry (the newest).
    - A body holding `\u{1b}[2K` keeps `[2K`.
    - stdout `not json`, `comments` not an array, or an entry with no `body`: `Failed { what: "gh pr view", .. }`.
    - Exit 1 with stderr `HTTP 502: boom`: `Failed` whose detail holds `exit 1` and `HTTP 502: boom`.
    - No recorded argument is `merge`, `comment`, `edit`, `close`, `-X` or `--method`.

In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_range.rs`), in a real temporary repository through `git_at`:

21. `changed_from`.
    - `changed_from(<c1>)`, after `c2` renamed `a.txt` to `b.txt` and `c3` changed `src/x.rs`, is exactly `a.txt`, `b.txt`, `src/x.rs` (sorted, both sides of the rename).
    - An untracked file is not listed.
    - `changed_from(<HEAD>)` is empty.
    - A well-formed id that is no commit gives `Failed { what: "git diff", .. }`.

In `orq-adapter-agent` (`crates/orq-adapter-agent/tests/session_fix.rs`), through `support.rs`'s fake agents:

22. The session file of a fix session.
    - A fake claude run with `Phase::Fix` and `.with_session_dir(D)` copies the session file while it runs. The copy is `{"v":1,"pgid":<its pid>,"phase":"fix"}` and a newline, and the file is empty after `run`.
    - With `S` written as `{"v":1,"pgid":<a live sleep's pid>,"phase":"fix"}` and a newline, `running(D)` is `Some(LiveSession::new(<pid>, <S>))`.

The `orq` binary (`crates/orq-cli/tests/run_fix.rs`), with the repository, fakes and rules above:
- `P` is the canonical project and `J` its journal;
- `G1` is HEAD after the GREEN's close commit, and `Fx` is HEAD after the fix;
- "Item 009 criterion 18's lines up to X" are that criterion's stdout lines up to X.

23. A review round, end to end. Item 009 criterion 18's repository and fakes, with these changes:
    - `shipcraft pr` call 1 prints the changes-requested sample (its refusal on stderr) and exits 1. Call 2 prints the approval and exits 0.
    - `gh` views: 1 open at HEAD (`$3` the branch), 2 open at HEAD (`$3` the branch), 3 merged (`$3` `13`).
    - Statuses: 1 `status-d3ac435-review-failure.json`, 2 `status-68d2538-success.json`.
    - The fake claude's fix run writes `crates/demo/src/fix.rs` and commits it as `fix: by the fake claude`.

    Expected:
    - orq exits 0, with stderr empty.
    - stdout is item 009 criterion 18's lines up to `orq: green committed: …`, then exactly the block under Behavior with `<g>` `G1`, `<f>` `Fx` and `<m>` `M`.
    - `claude.fix-prompt.1` holds `----- the review on U -----` and the first comment of `pr-comments-14.json` with `G1` for its head.
    - `git log --format=%s main..HEAD` is exactly `fix: by the fake claude`, `chore(shipcraft): close lock 66a3beb6a1da`, `feat: GREEN by the fake claude`, `test: RED for item 002`.
    - `J` holds six lines: the RED's two, the GREEN's two, then two lines that parse as exactly:
      - `{"v":1,"kind":"start","item":"002","phase":"fix","attempt":1,"agent":"claude","model":null,"effort":null,"at":<a number>,"pack":"none","red_commit":null,"lock":".shipcraft/locks/66a3beb6a1da.json","reason":"review","head":"<G1>"}`;
      - `{"v":1,"kind":"end","item":"002","phase":"fix","attempt":1,"at":<a number>,"result":"ok","exit":0,"timed_out":false,"session":"00000000-0000-0000-0000-000000000000","tokens":{"input":10,"cache_read":309274,"cache_write":62569,"output":1010,"reasoning":59},"cost_usd":0.5826468,"red_commit":null,"lock":null,"fix_commit":"<Fx>"}`.
    - `gh.comments` holds one line, and `shipcraft.calls` holds `pr` twice.
24. The CI cap. As criterion 23, with these changes:
    - `shipcraft pr` calls 1 and 2 print `shipcraft-pr-ci-failure-made.txt` (writing `ci.log` and the `runs.jsonl` row) and exit 1.
    - Statuses 1 and 2 are `status-ci-failure-made.json`.
    - Views 1 and 2 are open at HEAD (`$3` the branch).

    Expected:
    - orq exits 1.
    - stdout ends with `orq: pr #13 U at Fx`, `orq: shipcraft pr refused:`, the three quote lines of the made refusal, and `orq: ci failed at Fx: on this machine: shipcraft ci failed (exit code 1) (round 2 of 2)`.
    - stderr is exactly the CI cap refusal for item 002, PR 13, `failure` and `Fx`.
    - `claude.fix-prompt.1` holds `Failing cases in Shipcraft's run record: t::a` and `Shipcraft's CI log: <P>/.git/shipcraft/output/ci.log (read it there; orq does not copy it)`. It does not contain `SECRET_TOKEN`.
    - `claude.runs` holds two lines (the GREEN, one fix).
    - `J` holds six lines, the fifth with `"reason":"ci"`.
    - `gh.views` holds two lines.

    A second `orq run P 002` follows, with `gh` view 3 open at HEAD (`$3` the branch) and status 3 `status-ci-failure-made.json`. It resumes after the fix commit (choice 13) and exits 1.
    - Its stdout is exactly `orq: item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)`, `orq: resuming item 002 at pr on item/002-rounds-and-sha`, `orq: pr #13 U at Fx`, and `orq: ci failed at Fx: on this machine: shipcraft ci failed (exit code 1) (round 2 of 2)`.
    - Its stderr is the same cap refusal.
    - `claude.runs` still holds two lines, `J` six, and `shipcraft.calls` `pr` twice.
25. A fix that edits a test. As criterion 23, except that the fake claude's fix run makes two commits: first a change to `crates/demo/tests/red case.rs`, then `crates/demo/src/fix.rs`.
    - orq exits 1.
    - stderr is exactly the "protected paths" refusal for `item/002-rounds-and-sha`, naming `crates/demo/tests/red case.rs` with `(committed after G1)`, and its Next line with `G1` and 13.
    - `shipcraft.calls` holds `pr` once.
    - Both fix commits are on the branch (orq reverted nothing).
    - `J`'s sixth line has `"result":"refused"` and no `fix_commit`.
26. Signals.
    - As criterion 23, except that the fake claude's fix run waits for the session file, writes `claude.ready` and runs `exec /bin/sleep 300` without writing in the project. Once `claude.ready` exists, the test sends SIGINT to orq:
      - it exits 130;
      - stdout ends with `orq: fix started: claude (review round 1 of 2) at <G1>`;
      - stderr is exactly criterion 4's first three lines, with `U` written out and `H` replaced by `G1`;
      - `J`'s sixth line is the fix attempt's `interrupted` end;
      - the fake claude's group is gone (`/bin/kill -0` fails within 5 s);
      - `shipcraft.calls` holds `pr` once.
    - As criterion 23, except that `shipcraft pr` call 2 writes `shipcraft.ready` and runs `/bin/sleep 300`. Once `shipcraft.ready` exists, the test sends SIGTERM to orq:
      - it exits 143;
      - stderr is exactly the three lines of `interrupted_pr_refusal("SIGTERM", "item/002-rounds-and-sha", Some((13, U)))`;
      - `J`'s sixth line is the fix attempt's `ok` end.

In `crates/orq-cli/tests/run_pr.rs` (locked by item 009), changed in place:

27. `review_changes_requested_quote_shipcraft_and_stop_before_wait` keeps its name, fakes and repository, and every assert except these:
    - stdout gains one last line, `orq: review requested changes at <g>: on this machine: CHANGES REQUESTED, Blocking 1 (codex) (round 1 of 2)`;
    - stderr is exactly `orq refused: gh pr view failed`, `Why: exit 97` and item 009 choice 11's Next line for `item/002-rounds-and-sha`;
    - the assert that no `gh.calls` line is exactly `13` is replaced by: `gh.calls`'s last five lines are exactly `pr`, `view`, `13`, `--json`, `comments`;
    - `claude.runs` holds one line (no fix session).

    `gh.views` is still `view\n`. Nothing else in the file changes.

Expected size: 27 test cases (26 new and 1 changed). That is under the limit of 40 and this item's cap of 36. Shipcraft counts cases, so the cap counts cases. The budget, in cases per criterion:

- `orq-core` pure (`fix_prompt.rs`, `fix_types.rs`): 1 for each of 1 to 4, so 4.
- `orq-core` (`run_with_fixes.rs`): 1 for each of 5 to 16, so 12.
- `orq-adapter-journal`: 1 (17). `orq-adapter-shipcraft`: 2 (18, 19). `orq-adapter-github`: 1 (20). `orq-adapter-git`: 1 (21). `orq-adapter-agent`: 1 (22).
- The `orq` binary (`run_fix.rs`): 1 for each of 23 to 26, so 4 new, and 1 changed for 27 (`run_pr.rs`).

A criterion's sub-cases go inside its case, as in items 003 to 013: a packed case loops over its sub-cases, with each assert labelled by its sub-case. The PR gives the count of distinct scenarios once.

The RED may move a case between criteria, or split a packed case in two, but may not go past 36 cases in all, and it drops no criterion to fit. It changes no locked file except `crates/orq-cli/tests/run_pr.rs`, and there only what criterion 27 says. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.
