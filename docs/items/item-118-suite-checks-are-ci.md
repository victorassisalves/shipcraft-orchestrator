# Item 118: A red GitHub suite check opens a CI fix round

Lane: behavior
Area: app, ci, fix, github, run, shipcraft
Branch: item/118-suite-checks-are-ci

A new behavior, not a fix of shipped behavior: item 015 left "CI on GitHub (`[execution] ci = "github"`)" out of its scope, and no release of orq claims to read it. PR 149 (main fda524a) added the aggregate `suite` job to `.github/workflows/ci.yml` and the re-check workflow `.github/workflows/shipcraft.yml`, both idle while this repository's `.shipcraft.toml` keeps `ci = "local"`. Once the base's config says `ci = "github"` with `suite_checks = ["suite"]` (Shipcraft's recheck mode), Shipcraft 2.99.0's `shipcraft pr` waits for `shipcraft/ci` and every named check and runs the review only when all are green, and `shipcraft/ci` becomes only the commit re-check GitHub Actions posts. orq reads only `shipcraft/ci` and `shipcraft/review` (`crates/orq-core/src/pr.rs:493-604` at fda524a). So a red `suite` beside a green re-check prints `orq: ci passed at <h>: …` (`pr.rs:558`), and no CI fix round opens. A check that did not finish before Shipcraft gave up (`ci-github-no-status`) is read the same way. And item 015's evidence needs a failed `ci` row in the local `runs.jsonl` and a local `ci.log` (`crates/orq-adapter-shipcraft/src/lib.rs:601-673`; `crates/orq-core/src/pr/journaled/resumable/fixes.rs:226-246`), which CI on GitHub never writes. This item makes three changes:
- orq reads the base's `[execution] ci` and `suite_checks` as Shipcraft does;
- in recheck mode CI passes only when `shipcraft/ci` and every named check are green, and anything else at that head is a CI failure, never `ci passed`;
- a failed named check opens item 015's CI round with the failed Actions run's log as its evidence, kept in a file whose path the session gets.

With `ci = "local"` nothing changes: no new gh or shipcraft call, and the same bytes.

Status: ready for the RED. The pre-RED gate on the amended interface passed at 35e11d8 (Measured, fact 8). Drafted by Claude on 2026-12-12 at fda524a (main after PR 149; release 0.43.0; items 094 to 097, 100, 081 and 096 merged). Its pre-RED gate passed there on the first interface, with 18 cases (Measured, fact 6). Then an adversarial check amended it at 35e11d8 (main after item 098 merged as PR 150): the kept log now goes through orq's symlink guard and spec-04's write list (`failed_log(run, root, leaf)`, criterion 19, fact 7), and the open decisions take the heading `orq pending` reads. Every anchor of Process was re-checked by text at 35e11d8 and holds; item 098 touched `pr.rs` only at `Wait` and `run.rs` only at the queue sink. The gate was then run again at 35e11d8 on the amended interface and passed: 1,360 passed and 18 failed at RED, 1,378 passed at GREEN (fact 8; fact 6's 1,339 and 1,356 are fda524a's, before item 098's tests). The item has 19 new cases and measured 562 added code lines, 809.28 at 1.44x (565 and 813.6 with the README and spec-04 lines; fact 8), so no split. The owner gave the orchestrating session full autonomy for this item: it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, not a fix. The new cases fail against stubs (an `Err` with empty texts, or evidence with no GitHub line) and against today's `orq run`. `shipcraft red` runs without `--fix`, and there is no `Fixes release:` line. Recheck mode was never in orq's scope (item 015, "Out of this item"), and this repository has not turned it on.
- choice 2: no split. 19 new cases, under the cap of 24. The GREEN of the first interface measured 567 product lines, 816.48 at 1.44x (fact 6); the GREEN prototype of the amended interface measured 562 added code lines, 809.28 at 1.44x, and 565, 813.6 at 1.44x, with the README and spec-04 lines (fact 8), under 1,000. The GREEN's size gate stops above 694 raw lines. If a split is ever needed, the seam is the judgement (criteria 1 to 5 and 13 to 15, 18) versus the evidence (criteria 6 to 12, 16, 17 and 19), and number 119 is free.
- choice 3: the number. 118 is the number the orchestrating session gave. No file of `docs/items` claims 118 or 119 at fda524a (`ls docs/items`; a grep of `docs/` for `item 118`, `item-118`, `item 119` and `item-119` finds nothing).
- choice 4: what recheck mode is. It is `Recheck(names)` only when the config has `ci = "github"` and a non-empty `suite_checks` array of strings. `ci = "github"` with no `suite_checks` (Shipcraft's full mode, where `shipcraft/ci` from GitHub runs the suite), `ci = "local"`, `ci = "off"`, and a file or key that is missing are all `Status`: today's reading. An unreadable config is refused rather than guessed: TOML that does not parse, an `[execution]` that is not a table, or a `suite_checks` that is not an array of strings. Shipcraft refuses those configs itself, so orq never reads a mode Shipcraft would not run. Full mode is L1.
- choice 5: which config. It is the one Shipcraft judges the PR by, `Config::of_base` (Shipcraft v2.99.0, `nucleo/src/config.rs`): `.shipcraft.toml` at `refs/remotes/origin/<base>`, or the working tree's when that ref is not in the clone or has no such file. orq reads it at each judgement, after `shipcraft pr` has fetched the base, so it reads the mode the PR is judged by now.
- choice 6: where the read lives. There are two new core ports and one optional `FixPorts` builder. With the builder absent, every core fake and `run_pr` keep today's path untouched:
  - `CiConfig::ci_mode(base)` is implemented by the Shipcraft adapter, which already parses `.shipcraft.toml` for `protected` and is the one adapter that knows Shipcraft's format and rule. The core keeps `external = []` and parses no TOML. To read the base's blob, the adapter runs `git rev-parse --verify --quiet refs/remotes/origin/<base>^{commit}`, `git cat-file -e` and `git cat-file blob` in the project, with stdin closed, every `GIT_*` variable dropped, the short deadline and the stop flag.
  - `GithubChecks` (`check_runs`, `failed_log`) is implemented by `GhCli`, beside `Hosting`. `Hosting` "never gains a required method" and `PrPorts` "never grows", so the new reads take a port of their own, as `ReviewNotes` did in item 015.
  - `FixPorts::with_github_ci(config, checks)` is wired in `orq-app`'s `run_item` (ADR-012: the app holds the port wiring) with the same `ShipcraftCli` and `GhCli` it already builds.
  - Open decision (a).
- choice 7: the judgement, in recheck mode, at step 6, in this order:
  - A `shipcraft/ci` that is `failure` or `error` is a CI failure (`Report::Ci { passed: false }`), refused for a person with no fix session. In recheck mode it is the commit re-check (locks, sealed files, the hook files), which a fix session may not change (item 015 choice 8). This mirrors item 015 choice 4, where only a red suite opens a round. Its refusal names the re-check, not `ci.log`. The named checks are not read.
  - Each named check is then read as Shipcraft's `gh::check` reads it (v2.99.0, `nucleo/src/gh.rs`): its latest check runs of that name (`check-runs?check_name=…&filter=latest`) and the statuses with that context, already read. Any done and not successful is `failed`, else any not done is `pending`, else none is `missing`, else `green`. A check-runs answer out of shape is an error (fail closed), where Shipcraft reads it again.
  - Any `failed` named check is a CI failure that opens item 015's CI round (choice 8).
  - `shipcraft/ci` `success` with every named check `green` is CI passed: `orq: ci passed at <h>: <shipcraft/ci's description>; <name> green` for each name, then the review is read as today.
  - Anything else (`shipcraft/ci` pending or with no status, or a named check pending or missing) is a CI failure, refused with no fix session: there is no failed run to give one. This is the `ci-github-no-status` timeout. orq reads the states, not Shipcraft's refusal code. The named checks are read even when `shipcraft/ci` is pending, since Shipcraft stops at the first failed check while the re-check may still run.
  - Open decision (b).
- choice 8: the CI round's evidence on GitHub. The failed check runs' Actions runs are taken from each run's `details_url` (`…/actions/runs/<run>/job/<job>`, fact 2), each run once, in order. For each, orq runs `gh run view <run> --log-failed` and keeps its stdout in `<git dir>/orq/github-ci-<run>.log`: every control character but newline and tab dropped, at most its last `GITHUB_LOG_BYTES` (8 MiB) bytes, cut to start at a line's start. The file is one of orq's own files under spec-04's write list and item 068's guard: the `orq` folder is made through `links::folders` and refused when it is a symlink (before gh runs), the text goes to `github-ci-<run>.log.tmp` opened with `O_NOFOLLOW`, and that part file is renamed over the log's name, which replaces a link there and never follows it. The session gets the path, never the bytes, as item 015 choice 5 gives `ci.log`. A real failed log was 125,783 and 226,978 bytes, and its tail was the job's clean-up, with the failure in the middle (fact 3), so a short excerpt in the prompt would miss it. Masking: GitHub replaces the secrets it knows with `***`, and orq adds no masking of its own. The repository is public, so the log is already readable on GitHub. A `gh run view` that fails (four of six failed runs answered `failed to get run log: log not found`, fact 3) is refused for a person before the session, and no file is written. A failed check with no Actions run (a status, or another app's check) is refused the same way. Open decision (c).
- choice 9: the texts that named `shipcraft/ci` or `ci.log` and can be reached in recheck mode:
  - the round line reads `orq: ci failed at <h>: GitHub check <names> failed (round <r> of <cap>)`, through the round's status, whose context is the first failed name and whose description is `GitHub check <names> failed`;
  - the CI cap refusal gets a GitHub wording, with Why `<description> at <h>; …` and Next `read the failed check's log on GitHub (gh run view <run> --log-failed) …`;
  - the evidence lines are new (Frozen interface).
  - Item 015's "no CI record of Shipcraft" refusal is no longer reached in recheck mode: a GitHub round never reads `runs.jsonl`.
  - The replay cap's text (item 020) says "check shipcraft/ci and shipcraft/review at <h> yourself", which stays true in recheck mode, so it does not change (L3).
- choice 10: no new typed event. The new lines are `RunEvent::Line`s, and item 098 changes `crates/orq-core/src/run_event.rs`. `crates/orq-core/tests/run_event_sites.rs` scans only for typed texts, which this item does not print (fact 5).
- choice 11: the order. This item goes after item 098, which merged as PR 150 (main 35e11d8). Both change `crates/orq-core/src/pr.rs` (item 098 its `Wait::wait` first line, this item step 6, `cap` and the `Judge`) and `crates/orq-app/src/run.rs` (item 098 the queue sink, this item one line in `run_item`'s `FixPorts` chain). The anchors of Process were re-checked by text at 35e11d8 and hold, and the RED re-checks them again. Item 098's `crates/orq-core/tests/run_step_sites.rs` bans only its step texts, none of which this item prints.
- choice 12: the fixtures. `crates/orq-adapter-github/tests/fixtures/check-runs-suite-made.json` is made. It keeps the fields of the live answer read on 2026-12-12 for the `suite` check at fda524a (fact 2), with the URLs made neutral (`https://github.com/o/r/…`) and three runs (completed `failure`, completed `success`, `in_progress`). The binary cases build their statuses and check runs in the test with `serde_json`. Every Shipcraft line and refusal they replay is Shipcraft v2.99.0's text (fact 1). No live log is committed.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR):
- (a) choice 6: two ports and a builder, with the base config read by the Shipcraft adapter through git, against two alternatives. One splits the blob read into `orq-adapter-git` behind its own port, with the Shipcraft adapter only parsing the text: purer per adapter, but one more port and its wiring. The other adds provided methods to `ShipcraftFix` and `Hosting`.
- (b) choice 7: a red `shipcraft/ci` re-check, and a check not green when Shipcraft gave up, are refused for a person with no fix round, against opening a CI round for them (no evidence for the second; the first is about files a fix may not touch).
- (c) choice 8: the log by path in the git dir, against a bounded excerpt in the prompt (the review comment's way, item 015 choice 6), which would put log bytes in the agent's argument list.
- (d) choice 4: full mode (`ci = "github"` with no `suite_checks`) keeps today's reading, against judging it here too (L1).

The file is `docs/items/item-118-suite-checks-are-ci.md`, so the branch is `item/118-suite-checks-are-ci`. Run it with plain `orq run` from main once the re-checks and the gate of Process pass.

Sources:
- AGENTS.md (the Shipcraft block; format and lint), `.shipcraft/briefs/red.md` and `green.md`; `docs/README.md` (the items folder).
- ADR-003 and its amendment `docs/adr/adr-003-amendment-delivered-scope.md` (what orq reads of Shipcraft outside its command line); ADR-004 ("Ports for: … CI"); ADR-012 (the app holds the port wiring).
- Items 015 (choices 4, 5, 6 and 8; the CI round, its evidence and refusals; "Out of this item": CI on GitHub), 009 (step 6, choices 5, 6 and 17), 020 (the caps and the replay cap's text), 062, 066 (`orq pending` reads the open decisions' heading), 067 and 068 (orq's write list and its symlink guard), 079 (typed events), 098 (its files and Area) and 100 (the house format).
- `docs/specs/spec-04-cli.md`, "What orq writes" (the list orq writes only, orq's own files under `<D>/orq/`, and the symlink rule); `crates/orq-platform/src/links.rs` (`folders`, `open`, `Refused::detail`) and its callers in `crates/orq-adapter-journal/src/lib.rs` (the pack's part file and rename); `crates/orq-core/src/pending.rs` (`pending_open_decisions`).
- Shipcraft v2.99.0 (commit ea7b681), read in its public source: `nucleo/src/pr.rs` (`wait_github_ci`, its lines `shipcraft: waiting for GitHub shipcraft/ci and <names> at <short> (up to <limit> s)` and `shipcraft: CI at <n> s: shipcraft/ci <state>; <name> <word>`, its refusals `GitHub shipcraft/ci returned <state>; review did not run`, `GitHub check <name> failed; review did not run` and, with code `ci-github-no-status`, `CI was not green within <limit> s (<not green>); review did not run`, each shown as `PR #<n> is not ready: <why>`), `nucleo/src/gh.rs` (`check`, `Check`, `percent_encode`), `nucleo/src/config.rs` (`Config::of_base`), `nucleo/src/config/execution.rs` (the defaults: `ci = "local"`; `check_suite_checks`).
- This repository at fda524a: `.github/workflows/ci.yml` (the `suite` job, green only when `lint`, `test` and `windows-core` succeeded) and `.github/workflows/shipcraft.yml` (the re-check publishing `shipcraft/ci` with description `GitHub Actions (re-check)`).
- Code read at fda524a: `crates/orq-core/src/pr.rs` (`Round`, `Fixes`, `Judge`, `found`, `PrStage::round`, `cap`, `replayed`), `fix.rs` (`CiRecord`, `ShipcraftFix`, `ReviewNotes`, `Evidence`, `FixEvidence`, `write_evidence`, `FixPrompt`, `FixPorts`), `pr/journaled/resumable/fixes.rs` (`Fixes for JournalRows`, `round`); `crates/orq-adapter-shipcraft/src/lib.rs` (`ShipcraftCli`, `ci_record`, `protected`); `crates/orq-adapter-github/src/lib.rs` (`GhCli::run`, `statuses`, `ReviewNotes`); `crates/orq-app/src/run.rs` (`run_item`); `crates/orq-cli/tests/run_fix.rs`, `fixtures/run_support.rs` (the fakes and `Case`); `crates/orq-adapter-github/tests/gh_review.rs`, `crates/orq-adapter-shipcraft/tests/shipcraft_fix.rs`, `crates/orq-core/tests/fix_prompt.rs`, `run_event_sites.rs`; `architecture/blueprint.toml`.

## Discovery card

- Problem:
  - When Shipcraft runs the suite in GitHub checks, `orq run` reads only `shipcraft/ci`. A red `suite` beside a green re-check, or a check that never finished, is printed `ci passed`, and no CI fix round opens. When a round opens on GitHub, its evidence needs local Shipcraft files that CI on GitHub never writes.
- Success signal:
  - With the base's config in recheck mode, a failed `suite` check opens a CI round whose session gets the path of the failed run's log, kept in the git dir. After the fix, a green `shipcraft/ci` and `suite` print `ci passed … ; suite green`, and the run ends merged (criterion 13).
  - A check not green when Shipcraft gave up, a red re-check, a second failure at the cap and a log gh cannot give each stop with their own refusal and no `ci passed` line (criteria 14 to 17).
  - A local base config makes no check-runs call (criterion 18), and every locked case passes unchanged.
- Out of this item:
  - full mode, `ci = "github"` with no `suite_checks` (L1, open decision (d));
  - a fix round for a red re-check or for a check that never finished (open decision (b));
  - GitHub's review layer (`review = "github"`);
  - reading Shipcraft's own run record of a GitHub wait (it writes none: fact 1);
  - a Shipcraft command that shows the CI mode (ADR-003 amendment's open question);
  - `orq status` or `orq pending` showing a check's state.
- Process:
  - The RED starts from main after item 098 merged (35e11d8 or later). It stops and reports if any of these differ, each read by its text (all held at 35e11d8):
    - `crates/orq-core/src/pr.rs`'s step 6 does not read `first("shipcraft/ci")` and `first("shipcraft/review")`, or does not print `"orq: ci passed at {h}: {description}"`;
    - `Fixes` (`pub(crate) trait Fixes`) lacks `ci_record`;
    - `cap` does not print `read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir)`;
    - `crates/orq-core/src/fix.rs` lacks `pub trait ShipcraftFix`, `enum Evidence` with `Ci` and `Review`, or `FixPorts::new(resume, shipcraft, notes, range)`;
    - `crates/orq-app/src/run.rs`'s `run_item` does not build `FixPorts::new(&resume, &shipcraft, &gh, &git)`;
    - `GhCli` does not implement `orq_core::Hosting` with `statuses` reading `commits/<sha>/status?per_page=100`;
    - a file of `crates/*/tests` or `crates/*/src` already names `CiMode`, `CiConfig`, `GithubChecks`, `CheckRun` or `github-ci-`;
    - `orq_platform::links` lacks `folders(root, below)`, `open(options, root, leaf, flags)` or `Refused::detail(prefix)`, or `docs/specs/spec-04-cli.md`'s "orq's own files" line under `<D>/orq/` names more than `run.lock`, `session.json` and `session.json.tmp`.
    It re-checks that 118 is still free.
  - Pre-RED gate (the orchestrating session, in a scratch clone with its own target folder, deleted afterwards). It was done at fda524a on 2026-12-12 on the first interface and passed (fact 6). The interface was amended after it (`failed_log(run, root, leaf)`, criterion 19, fact 7), so the gate was run again at main 35e11d8 before the RED, on the amended stubs and tests, and passed (fact 8): at RED criteria 1 to 17 and 19 failed and criterion 18 passed; at GREEN the workspace passed whole; the size is recorded in fact 8.
  - The RED adds the stubs. In `crates/orq-core/src/fix.rs` they go in their final form from the Frozen interface, right before `pub trait VcsRange`: `CiMode`, `CiConfig`, `CheckRun` and its getters, `GithubChecks` and `GITHUB_LOG_BYTES`. Also `FixEvidence::github` with its final signature, returning `FixEvidence::ci(head, status, &CiRecord::new("", "", &[], ""))`, its unused parameters with a leading `_`. In the adapters, `impl orq_core::CiConfig for ShipcraftCli` and `impl orq_core::GithubChecks for GhCli` each return `Err(ToolError::Failed { what: String::new(), detail: String::new() })`. It changes nothing else: no `FixPorts::with_github_ci`, no wiring, no judgement. It writes the four test files and the fixture of Acceptance criteria. It runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the fixture, the stubs and the lock in one commit, `test: RED for item 118`. At RED, criteria 1 to 17 and 19 fail and criterion 18 passes (the control). Fact 6 measured that for criteria 1 to 18 on the first interface, and fact 8 for criteria 1 to 19 on the amended one.
  - The GREEN fills the stubs as Behavior says and wires `with_github_ci` in `orq-app`. It adds the README line and the spec-04 entries (Docs), runs `cargo fmt` and clippy, and runs the affected tests with `--locked`:
    - `cargo test -p orq-core -p orq-adapter-shipcraft -p orq-adapter-github --locked`;
    - `cargo test -p orq-cli --locked` whole, since every `run*.rs` case drives the new config read through the binary;
    - `cargo test -p orq-arch --locked`.
    Before committing it records `git diff --no-renames --numstat` without tests, for the PR body. If the added product lines times 1.44 exceed 1,000, it stops with no commit and reports. Otherwise it makes one commit.
  - After the merge, the orchestrating session amends ADR-003's amendment in Hands-off, the source of truth for ADRs (ADR-010). The amendment gains orq's read of `.shipcraft.toml`'s `[execution] ci` and `suite_checks` at `origin/<base>`, and the GitHub reads of `check-runs` and `gh run view --log-failed`. Turning recheck mode on in this repository (`.shipcraft.toml` on main) is the owner's call, after this item merges, and is not part of it.

## Measured for this item

Facts 1 to 5 were read on 2026-12-12 at fda524a, and Shipcraft at v2.99.0. Fact 6 is the gate on the first interface. Fact 7 is the amendment at 35e11d8, and fact 8 the gate run again on it.

1. Shipcraft v2.99.0's GitHub wait (`nucleo/src/pr.rs`, `wait_github_ci`). With `[execution] ci = "github"` and review local, `shipcraft pr` prints `shipcraft: waiting for GitHub shipcraft/ci and suite at <short> (up to <ci_timeout> s)`, then a `shipcraft: CI at <n> s: shipcraft/ci <state>; suite <word>` line each time the states change. It stops in four ways:
   - on `shipcraft/ci` `failure` or `error`: `GitHub shipcraft/ci returned <state>; review did not run`;
   - on a failed named check: `GitHub check <name> failed; review did not run`;
   - with `shipcraft/ci` `success` and every check green: the review runs;
   - at the limit: code `ci-github-no-status`, `CI was not green within <limit> s (<each not green, as "shipcraft/ci <state>" or "<name> <word>">); review did not run`.
   Each stop is refused as `shipcraft refused: PR #<n> is not ready: <why>`, with Why `merging requires green CI and review on the latest PR commit` and Next `fix what the layer reported, commit and run shipcraft pr again`, and exits 1. It posts no `shipcraft/review` and writes no `ci` row to `runs.jsonl`. `gh::check` reads both the check runs (`check_name`, `filter=latest`, `per_page=100`, `total_count` equal to the array's length) and the combined status. A completed run is green only with conclusion `success`, and a status is done at `success`, `failure` or `error`. `Config::of_base` reads `origin/<base>`'s `.shipcraft.toml`, else the working tree's. `[execution] ci` defaults to `local`.
2. The live check-runs answer of the `suite` check at fda524a (`gh api repos/{owner}/{repo}/commits/<fda524a>/check-runs?check_name=suite&filter=latest&per_page=100`, read only): `total_count` 1, and one run with `name` `suite`, `status` `completed`, `conclusion` `success`, and `details_url` and `html_url` both of the form `https://github.com/<owner>/<repo>/actions/runs/<run>/job/<job>`. Its other keys are `app`, `check_suite`, `completed_at`, `external_id`, `head_sha`, `id`, `node_id`, `output`, `pull_requests`, `started_at` and `url`. The Actions run's id is only in the URL (`check_suite.id` is not it).
3. `gh run view <run> --log-failed` on this repository's six most recent failed `ci` runs, read only. Four exited 1 with `failed to get run log: log not found`; each of the four had no job (`gh run view <run> --json jobs`), as a workflow file error leaves a run. Two exited 0 with 226,978 and 125,783 bytes. Every line was `<job>\tUNKNOWN STEP\t<time> <text>`: gh could not match the steps, so it printed the failed job's whole log. There was no ESC and no CR, and the last lines were the post-job clean-up.
4. orq's reads at fda524a:
   - step 6 reads the combined status only (`GhCli::statuses`, `commits/<sha>/status?per_page=100`; `pr.rs:493-604`);
   - `orq: ci passed at {h}: {description}` is printed on `shipcraft/ci` `success` alone (`pr.rs:551-559`);
   - a `failure` opens a round whose evidence comes from `ShipcraftFix::ci_record` (`fixes.rs:226-246`), else the refusal `no CI record of Shipcraft at <h>`;
   - the cap's Next names `shipcraft/output/ci.log` (`pr.rs:965`);
   - no product code reads `[execution]`.
   In `crates/orq-cli/tests`, every `orq run` fake gh exits 97 on a call it does not expect, and every fixture `.shipcraft.toml` has `ci = "local"` or no `[execution]`. So a local run that made a new gh call would fail a locked case.
5. `crates/orq-core/tests/run_event_sites.rs` looks for typed texts (`"orq: pr #"`, `"orq: fix started: "` and others) outside `run_event.rs`. The new lines (`orq: ci passed at`, `orq: ci failed at`) are not among them. `architecture/blueprint.toml` allows `orq-adapter-*` on `core` and `support` with no external limit, and `orq-app` on `adapters`. No manifest or `Cargo.lock` changes: `toml`, `serde_json` and `orq-platform` are already dependencies of the two adapters.
6. The pre-RED gate at fda524a (2026-12-12), passed, in a scratch clone with its own target folder:
   - The RED state (the stubs of Process, the four test files and the fixture): `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` gave 1,339 passed and 17 failed in 336 test targets. The 17 are criteria 1 to 17, each on its stub or on today's `orq run`. Criterion 18 passed, and every locked case passed.
   - The GREEN state (Behavior over the RED): fmt and clippy were clean. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` passed whole: 1,356 passed and 0 failed in 336 test targets, the 17 of the RED among them. Every `run*.rs` and `queue*.rs` case of `orq-cli` passed, `json_snapshots.rs`, `run_fix.rs` (4), `orq-core`'s `run_with_fixes.rs`, `fix_prompt.rs` and `run_event_sites.rs`, and `orq-arch` whole. The one-minute load was below 10 when each full run started. `x86_64-pc-windows-msvc` is not installed on the gate's machine. The change adds no `cfg`, and the new test files use the Unix fakes as their neighbours do.
   - After the full runs, two changes were made and re-run alone: the log's path is built with `crate::paths::join` (item 083) in place of `Path::join`, the same line count, and criterion 17 gained its `shipcraft/ci` pending, no-status and no-run sub-cases. At GREEN, fmt and clippy were clean, `cargo test -p orq-core -p orq-adapter-item-files -p orq-arch --locked` passed (654), and `run_github_ci.rs` (6) and `run_fix.rs` (4) passed. With the product files at main, `run_github_ci.rs` failed criteria 13 to 17 and passed criterion 18. `cargo test -p orq-adapter-item-files --locked` loaded this file.
   - The size, as `git diff --no-renames --numstat` against main without `crates/*/tests`: 567 lines added and 3 removed, 816.48 at 1.44x. By file: `crates/orq-core/src/pr.rs` +154 −1, `fix.rs` +126 −2, `pr/journaled/resumable/fixes.rs` +50, `crates/orq-adapter-github/src/lib.rs` +120, `crates/orq-adapter-shipcraft/src/lib.rs` +115, `crates/orq-app/src/run.rs` +1, `README.md` +1. The RED's stubs were 98 lines (`fix.rs` +77, the adapters +11 and +10). The tests were 847 lines (`run_github_ci.rs` 540, `gh_checks.rs` 155, `ci_mode.rs` 111, `fix_prompt_github.rs` 41) and the fixture 1.
7. The amendment after an adversarial check, read on 2026-12-12 at 35e11d8 (main after item 098 merged as PR 150), measured by fact 8: the GREEN patch of fact 6 no longer exists.
   - `docs/specs/spec-04-cli.md` says orq writes only what its list names, lists under `<D>/orq/` only `run.lock`, `session.json` and `session.json.tmp`, and requires each folder orq makes or uses below `<G>` and `<D>` to refuse a symlink, its files opened with `O_NOFOLLOW` or renamed over their name (item 068). Every writer of orq's own files goes through `orq_platform::links::folders` and `links::open` (`crates/orq-adapter-journal/src/lib.rs`, `crates/orq-adapter-agent/src/lib.rs`). The first `failed_log(run, to)` had no trusted root to guard from, and the item 067 write-set harness is not used by `run_github_ci.rs`, so no case caught it. Hence `failed_log(run, root, leaf)`, the part file and rename, the spec-04 entries and criterion 19.
   - `orq pending` reads an item's open decisions only under a heading that starts `Open decisions for Victor` (`crates/orq-core/src/pending.rs`, `pending_open_decisions`), as 52 of the 53 item files with such a heading write it. This file now uses it.
   - The anchors of Process all hold by text at 35e11d8. Item 098 touched `pr.rs` only at `Wait` and `run.rs` only at the queue sink, and its `run_step_sites.rs` bans none of this item's texts.
   - Size, estimated: fact 6's 567 added lines, plus about 20 in `crates/orq-adapter-github/src/lib.rs` for the guard, the part file and the rename, plus 2 changed lines in `docs/specs/spec-04-cli.md`: about 590, about 850 at 1.44x. Criterion 19 adds about 45 test lines. Fact 8 measured both: 562 code lines in place of about 590, and 927 test lines.

8. The pre-RED gate run again at 35e11d8 (main after item 098) on 2026-12-12, on the amended interface, passed. It ran in two scratch clones of 35e11d8, one for the RED and one for the GREEN, each with its own target folder, both deleted afterwards; the GREEN clone took the RED's patch unchanged, and its `crates/*/tests` matched the RED's byte for byte.
   - The RED state (the stubs of Process, the four test files and the fixture): `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` were clean. `env -u ORQ_SESSION cargo test --workspace --locked --no-fail-fast` gave 1,360 passed and 18 failed over 341 `test result` lines, and `error: 4 targets failed`: `gh_checks` (criteria 6 to 11 and 19), `ci_mode` (1 to 5), `run_github_ci` (13 to 17) and `fix_prompt_github` (12). The 18 are criteria 1 to 17 and 19, each on its stub or on today's `orq run`. Criterion 18 passed, and every locked case passed.
   - The GREEN state (Behavior over the RED): fmt and clippy were clean. The same full run passed whole: 1,378 passed and 0 failed over 341 `test result` lines, the RED's 1,360 plus its 18. Before it, the four new targets (5, 7, 1 and 6 cases), `orq-arch`, `orq-adapter-item-files` (this file loads) and `run_fix.rs` (4) passed alone. The one-minute load was below 10 when each full run started.
   - The size, as `git diff --no-renames --numstat` against 35e11d8 without `crates/*/tests` and this file: 562 code lines added and 5 removed, 809.28 at 1.44x; with `README.md` (+1) and `docs/specs/spec-04-cli.md` (+2 −2), 565 added, 813.6 at 1.44x. By file: `crates/orq-core/src/pr.rs` +136 −1, `fix.rs` +128 −2, `pr/journaled/resumable/fixes.rs` +53, `crates/orq-adapter-github/src/lib.rs` +130 −2, `crates/orq-adapter-shipcraft/src/lib.rs` +114, `crates/orq-app/src/run.rs` +1. The RED's stubs were 103 lines (`fix.rs` +79, the GitHub adapter +15, the Shipcraft adapter +9). The tests were 927 lines (`run_github_ci.rs` 544, `gh_checks.rs` 235, `ci_mode.rs` 110, `fix_prompt_github.rs` 38) and the fixture 1.
   - One text was made consistent after the gate: `failed_log`'s doc comment now says no `.tmp` that orq made is left. A link already at `<leaf>.tmp` is refused (criterion 19) and left as it is, as Behavior says; the GREEN prototype did so.

## Behavior

### `orq-core`

- `fix.rs` gains the types and ports of the Frozen interface, `Evidence::Github { checks, logs }` with `FixEvidence::github`, whose `reason()` is `FixReason::Ci`, and `FixPorts::with_github_ci`, kept in a new `github: Option<(&dyn CiConfig, &dyn GithubChecks)>` field, `None` in `FixPorts::new`.
- `write_evidence` writes for `Evidence::Github` one line per failed check, `GitHub check <name> failed at <head>: <url>`, then one line per log, `GitHub's CI log of Actions run <run>: <path> (its failed steps, as gh run view <run> --log-failed prints them; read it there; orq does not copy it)`. Names and URLs have every control character dropped. The `Ci` and `Review` blocks are unchanged.
- `pr.rs`:
  - `Round` gains `github: Option<Vec<CheckRun>>`, `None` on every path item 015 built.
  - `Fixes` gains `ci_mode(base)` and `check_runs(head, name)`. `JournalRows` answers them through `FixPorts::github`, and without it `Ok(CiMode::Status)` and `Ok(vec![])`.
  - `Judge` gains `base`.
  - At step 6, after the statuses are read, `found` reads the mode through `rows.fixes()`: `Status` when there is no fix hook, a port error refused as the hosting's are (`Judge::port`). In `Recheck(names)` it runs choice 7's judgement (`Judge::recheck`), which returns the `ci passed` suffix or stops. Then today's `match` on `shipcraft/ci` runs unchanged, and its success line gains the suffix, empty in `Status`.
  - `cap` gains a first arm for a round with `github`: choice 9's texts.
- `pr/journaled/resumable/fixes.rs`: `round`'s evidence step gains an arm for a round with `github`, before item 015's CI arm. It reads choice 8's runs, calls `failed_log(run, &git_dir, &leaf)` for each, with `leaf` = `format!("orq/github-ci-{run}.log")`, builds the path the prompt shows with `crate::paths::join(&git_dir, &leaf)` (item 083: every path the core builds joins with `/`), and gives the refusals of the Frozen interface. A GitHub round never calls `ShipcraftFix::ci_record`. Everything after the evidence is item 015's, unchanged: the brief, `protected(&[])`, the session, its facts and its rows.

### The adapters

- `orq-adapter-shipcraft`: `impl orq_core::CiConfig for ShipcraftCli` with the git reads of choice 6 and the parse of choice 4. Its errors are `ToolError::Failed { what: "shipcraft config", detail }`: the TOML error, `[execution] is not a table`, `[execution] suite_checks is not an array of strings`, `[execution] suite_checks holds a value that is not a string`, `git rev-parse <ref> failed`, `git cat-file blob <object> failed`, `<object> is not UTF-8`, `cannot read <path>: <error>`, `cannot run git: <error>`. The shipcraft program is never run.
- `orq-adapter-github`: `impl orq_core::GithubChecks for GhCli` through its `run`, with the same environment, deadline and stop as every gh call:
  - `check_runs` runs `gh api repos/{owner}/{repo}/commits/<sha>/check-runs?check_name=<name, percent-encoded as Shipcraft does>&filter=latest&per_page=100`. Each run becomes a `CheckRun`: `Success` for `completed` with `success`, `Failure` for `completed` with any other conclusion, `Pending` for any other `status` with a `null` or absent conclusion. `run` is the number after `/actions/runs/` in `details_url` (else `html_url`), and `url` that URL, control characters dropped. A non-zero exit, a `total_count` that is not the array's length, or a run out of shape is `Failed { what: "gh api", detail }`.
  - `failed_log(run, root, leaf)` first makes `leaf`'s folder under `root` with `orq_platform::links::folders(root, <leaf's folder>)`, before gh runs. It then runs `gh run view <run> --log-failed`, opens `<leaf>.tmp` through `links::open` (create, write, truncate; `no_follow` always), writes choice 8's text there, and renames it over `root/leaf` (spec-04's rename rule: a link at `leaf` is replaced, never followed). `<path>` below is `root.join(leaf)` as displayed.
    - A symlink on a folder or on `<leaf>.tmp` is `Failed { what: "gh run view", detail: "cannot write <path>: <part> is a symlink" }` (`Refused::detail`, `<part>` relative to `root`), and nothing is written through it.
    - A non-zero exit is `Failed { what: "gh run view", detail: <exit and the last stderr line, as every gh error> }` and writes nothing.
    - Any other write error is `Failed { what: "gh run view", detail: "cannot write <path>: <error>" }`. A `<leaf>.tmp` that orq made is removed on an error, so on any error `root/leaf` is unchanged and no part file that orq made is left; a link already at `<leaf>.tmp` is refused and left as it is.
    - Not Unix, `links::folders` refuses before anything is made, as every guarded writer does (item 068).

### `orq-app`

- `run_item` chains `.with_github_ci(&shipcraft, &gh)` on its `FixPorts`, right after `FixPorts::new(&resume, &shipcraft, &gh, &git)`.

### Docs (in the GREEN commit)

- `README.md`, under `orq run`'s flags, one line: when the base branch's `.shipcraft.toml` leaves the suite to GitHub checks (`[execution] ci = "github"` with `suite_checks`), CI passes only when `shipcraft/ci` and every named check are green, and a CI fix round gets the failed GitHub Actions run's log (item 118).
- `docs/specs/spec-04-cli.md`, "What orq writes":
  - the "orq's own files" line gains `<D>/orq/github-ci-<run>.log` with its `github-ci-<run>.log.tmp` (item 118);
  - the symlink line gains the log's `.tmp` among the files opened with `O_NOFOLLOW`, and the log (item 118) among the files renamed over their name.

## Frozen interface

In `orq-core` (`crates/orq-core/src/fix.rs`, re-exported at the crate's root):

```rust
/// How the base branch's `.shipcraft.toml` runs CI (item 118).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CiMode {
    /// `shipcraft/ci` alone is the CI fact: `ci = "local"`, or `ci = "github"` without
    /// `suite_checks` (items 009 and 015).
    Status,
    /// `ci = "github"` with `suite_checks`: `shipcraft/ci` is GitHub's commit re-check, and
    /// each named check runs the suite.
    Recheck(Vec<String>),
}

/// Port: the CI mode Shipcraft judges a PR by (item 118). Never gains a required method.
pub trait CiConfig {
    /// `[execution] ci` and `suite_checks` of `.shipcraft.toml` at `origin/<base>`, else of the
    /// working tree's, as Shipcraft reads them for `shipcraft pr`; a missing file or key is
    /// Shipcraft's default, `Status`.
    fn ci_mode(&self, base: &str) -> Result<CiMode, ToolError>;
}

/// One check run of a commit, as GitHub reports it (item 118).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRun { /* private: name, state, run, url */ }
impl CheckRun {
    /// `state`: `Success` for a completed run that succeeded, `Failure` for any other
    /// completed one, `Pending` for one not completed. `run`: the Actions run it belongs to.
    pub fn new(name: &str, state: StatusState, run: Option<u64>, url: &str) -> CheckRun;
    pub fn name(&self) -> &str;
    pub fn state(&self) -> StatusState;
    pub fn run(&self) -> Option<u64>;
    pub fn url(&self) -> &str;
}

/// Port: GitHub's checks and the log of a failed Actions run (item 118). Never gains a
/// required method. Never writes to GitHub.
pub trait GithubChecks {
    /// The latest check runs named `name` at `commit`, in GitHub's order.
    fn check_runs(&self, commit: &Sha, name: &str) -> Result<Vec<CheckRun>, ToolError>;
    /// `gh run view <run> --log-failed`, kept at `root/leaf`: every control character but
    /// newline and tab dropped, at most its last `GITHUB_LOG_BYTES` bytes, from a line's
    /// start. `leaf`'s folders are made under `root` refusing a symlink (item 068); the text
    /// goes to `<leaf>.tmp`, opened without following a link, renamed over `leaf`. On an
    /// error `root/leaf` is unchanged and no `.tmp` that orq made is left.
    fn failed_log(&self, run: u64, root: &Path, leaf: &str) -> Result<(), ToolError>;
}

/// How many bytes of a failed Actions run's log orq keeps (item 118).
pub const GITHUB_LOG_BYTES: usize = 8 * 1024 * 1024;

impl FixEvidence {
    /// Item 118: `checks`, the failed suite checks; `logs`, each Actions run's id and the
    /// path of its log, as shown. Its reason is `FixReason::Ci`.
    pub fn github(
        head: Sha,
        status: &CommitStatus,
        checks: &[CheckRun],
        logs: &[(u64, &str)],
    ) -> FixEvidence;
}

impl<'a> FixPorts<'a> {
    /// Item 118: each judgement reads the base's CI mode through `config`; in recheck mode,
    /// the named checks and a failed run's log through `checks`. Without it, nothing changes.
    pub fn with_github_ci(
        self,
        config: &'a dyn CiConfig,
        checks: &'a dyn GithubChecks,
    ) -> FixPorts<'a>;
}
```

In the adapters: `impl orq_core::CiConfig for orq_adapter_shipcraft::ShipcraftCli` and `impl orq_core::GithubChecks for orq_adapter_github::GhCli`, with the calls, the errors (`what` `shipcraft config`, `gh api`, `gh run view`) and the kept log of Behavior. The log of run `<run>` is kept at `<git dir of the item's checkout>/orq/github-ci-<run>.log`: the core passes that git dir as `root` and `orq/github-ci-<run>.log` as `leaf`.

The lines and refusals of `orq run` in recheck mode (`<h>` the judged head, `<n>` the PR's number, `<url>` its URL, `<branch>` the item's branch):
- CI passed: `orq: ci passed at <h>: <shipcraft/ci's description>; <name> green`, with one `; <name> green` per named check in `suite_checks`' order. Then the review is read as today.
- A failed named check: `orq: ci failed at <h>: GitHub check <failed names, joined by ", "> failed (round <r> of <cap>)`, after Shipcraft's quoted refusal (`orq: shipcraft pr refused:` and its `orq: > ` lines, as today). Then item 015's round: `orq: fix started: <role> (ci round <r> of <cap>) at <h>`, its fix rows with `"reason":"ci"` and `"head":"<h>"`, unchanged.
- The fix prompt's evidence block, between the interface block and the rule lines: one `GitHub check <name> failed at <h>: <check url>` per failed check run, then one `GitHub's CI log of Actions run <run>: <path> (its failed steps, as gh run view <run> --log-failed prints them; read it there; orq does not copy it)` per run.
- A red re-check (exit 1, no fix session): `orq refused: GitHub's shipcraft/ci re-check did not pass on PR #<n>`, `Why: shipcraft/ci is <failure|error> at <h>: <description>; with [execution] suite_checks it re-checks the PR's commits (locks, sealed files), which a fix session does not change`, `Next: read the GitHub Actions run that posted shipcraft/ci at <h> (gh run list --commit <h>), fix what it reports on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
- Not green (exit 1, no fix session): `orq refused: GitHub CI was not green at <h> on PR #<n>`, `Why: shipcraft/ci <success|pending|no status>, <name> <green|pending|missing>[, …]; orq counts a check that is not green after shipcraft pr as a CI failure, and starts a fix session only for a failed one`, `Next: check the checks of PR #<n> on <url>, then run shipcraft pr on <branch> again (it waits up to [execution] ci_timeout) and merge it yourself with shipcraft merge <n>`.
- The CI cap: `orq refused: item <id> reached its CI round cap on PR #<n> (<cap> failure[s] in a row)`, `Why: GitHub check <names> failed at <h>; orq starts no fix session past the cap, and the item waits for a person`, `Next: read the failed check's log on GitHub (gh run view <run> --log-failed) and fix the failure on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`. `<run>` is the first failed run's. With none, the first failed run's URL, else the PR's.
- No log (exit 1, no fix session, no fix row):
  - `gh run view` failing gives item 015's port refusal: `orq refused: gh run view failed`, `Why: <exit and gh's last stderr line>`, `Next: read the failed check on <url>, fix it on <branch> as AGENTS.md says, then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>`.
  - With no Actions run: `orq refused: no GitHub CI log at <h>`, `Why: GitHub check <names> failed at <h>, and no failed check names a GitHub Actions run`, with the same Next.
  - With a failed check that names no Actions run (a failed commit status counts as one) beside one that does: `orq refused: no GitHub CI log at <h>`, `Why: GitHub check <names> failed at <h>, and a failed check names no GitHub Actions run`, with the same Next. orq checks this before any `gh run view` call, so it writes no log.

Unchanged: every line, refusal, row and exit code of `orq run` in `Status` mode; `ShipcraftFix`, `ReviewNotes`, `Hosting`, `PrPorts`, `FixPorts::new` and every other builder; item 015's `CiRecord`, its evidence and its refusals; the replay cap's text; `RunEvent`; the journal's rows and their fields; `architecture/blueprint.toml`; every manifest and `Cargo.lock`. The tests call `CiConfig::ci_mode`, `GithubChecks::check_runs` and `failed_log`, `CheckRun`, `GITHUB_LOG_BYTES`, `FixEvidence::github` and `FixPrompt`, and drive `orq run` through the binary.

## Acceptance criteria (countable)

Criteria 1 to 5 are `#[test]` functions in `crates/orq-adapter-shipcraft/tests/ci_mode.rs`, a new file. Helpers:
- `cli(c)` is `ShipcraftCli::with_program(&c.project, &c.root.join("missing-program"))`;
- `LOCAL` is `[execution]\nci = "local"\nreview = "local"\n`;
- `RECHECK` is `shipcraft_min = "2.99"\n[execution]\nci = "github"\nreview = "local"\nsuite_checks = ["suite", "lint check"]\n`, read as `recheck()` = `CiMode::Recheck(vec!["suite".into(), "lint check".into()])`;
- `project(c, base, tree)` inits the case's repository, commits `README.md` and, when `base` is `Some`, `.shipcraft.toml` with that text, and points `refs/remotes/origin/main` at that commit (`git update-ref`). Then it writes `tree` as the working tree's `.shipcraft.toml`, uncommitted, or removes it when `None`.

1. `the_base_config_on_github_with_suite_checks_is_recheck`: `project(Some(RECHECK), Some(LOCAL))`; `ci_mode("main")` is `Ok(recheck())`.
2. `the_base_config_wins_over_the_working_tree`: `project(Some(LOCAL), Some(RECHECK))`; `ci_mode("main")` is `Ok(CiMode::Status)`.
3. `without_the_base_or_its_file_the_working_tree_is_read`: three cases.
   - A repository with no commit and `RECHECK` in the tree (no `origin/main`) gives `Ok(recheck())`.
   - `project(None, Some(RECHECK))` (`origin/main` without the file) gives `Ok(recheck())`.
   - `project(None, None)` gives `Ok(CiMode::Status)`.
4. `only_github_with_named_checks_is_recheck`: for each base config, with `Some(RECHECK)` in the tree, `ci_mode("main")` is `Ok(CiMode::Status)`:
   - `[execution]\nci = "github"\n`;
   - the same with `suite_checks = []`;
   - `ci = "local"` with `suite_checks = ["suite"]`;
   - `shipcraft_min = "2.99"\n` alone;
   - `ci = "off"` with `suite_checks = ["suite"]`.
5. `a_ci_config_orq_cannot_read_is_refused`: for each base config, with `Some(LOCAL)` in the tree, `ci_mode("main")` is `Err(ToolError::Failed { what: "shipcraft config", detail })` with `detail` not empty:
   - `suite_checks = "suite"`;
   - `suite_checks = ["suite", 1]`;
   - `execution = "github"`;
   - `[execution\nci = "github"\n`, which does not parse.

Criteria 6 to 11 and 19 are `#[test]` functions in `crates/orq-adapter-github/tests/gh_checks.rs`, a new file. The fake gh (`cli(c, stdout, stderr, code)`) appends each argument as a line to `gh.calls`, prints the file `gh.stdout` (written with `stdout`) and `stderr`, and exits with `code`. It runs through `GhCli::with_program(...).with_environment(&[("PATH", <bin>), ("HOME", <home>)])`. `H` is `68d2538787714139583150e290eeaac5d4742506`.

6. `check_runs_reads_the_latest_runs_of_that_name`: with `fixtures/check-runs-suite-made.json`, `check_runs(H, "suite")` is three runs, each with its own run and URL `https://github.com/o/r/actions/runs/<run>/job/<job>`: `CheckRun::new("suite", Failure, Some(4242), …/4242/job/301)`, `(… Success, Some(4243), …/4243/job/302)` and `(… Pending, Some(4244), …/4244/job/303)`. `gh.calls` is exactly `api` and `repos/{owner}/{repo}/commits/<H>/check-runs?check_name=suite&filter=latest&per_page=100`.
7. `a_check_name_is_percent_encoded`: with `{"total_count":0,"check_runs":[]}`, `check_runs(H, "lint check/β&x")` is `Ok(vec![])`, and the path's name is `lint%20check%2F%CE%B2%26x`.
8. `check_runs_out_of_shape_or_not_read_are_errors`: each is `Err(Failed { what: "gh api", detail })` with `detail` not empty:
   - the fixture with `"total_count": 4`;
   - a run's conclusion `1`;
   - a run's name `null`;
   - `not json`;
   - the fixture with exit 1.
9. `failed_log_keeps_githubs_log_in_the_file_given`: the stdout `test\tRun tests\t2026-12-12T04:19:00Z failures:\r\n\u{1b}[31mt::a\u{1b}[0m panicked\n` is written by `failed_log(4242, <root>/git dir, "orq/github-ci-4242.log")` to `<root>/git dir/orq/github-ci-4242.log`, its folder made, with no `github-ci-4242.log.tmp` left, as `test\tRun tests\t2026-12-12T04:19:00Z failures:\n[31mt::a[0m panicked\n`. `gh.calls` is exactly `run`, `view`, `4242`, `--log-failed`.
10. `failed_log_keeps_its_last_bytes_from_a_line_start`: the stdout is `first line\n`, then `GITHUB_LOG_BYTES / 100 + 10` lines of 99 `x`, then `last line\n`. The file is at most `GITHUB_LOG_BYTES` long and longer than `GITHUB_LOG_BYTES - 100`. It ends with `last line\n`, starts with a whole `x` line, and is a suffix of the stdout.
11. `a_failed_log_gh_cannot_read_writes_nothing`: with stderr `failed to get run log: log not found\n` and exit 1, `failed_log(9, <root>, "orq/github-ci-9.log")` is `Err(Failed { what: "gh run view", detail: "exit 1: failed to get run log: log not found" })`, neither `<root>/orq/github-ci-9.log` nor `<root>/orq/github-ci-9.log.tmp` exists, and `gh.calls` is `run`, `view`, `9`, `--log-failed`.

Criterion 12 is a `#[test]` function in `crates/orq-core/tests/fix_prompt_github.rs`, a new file.

12. `the_fix_prompt_names_githubs_failed_checks_and_their_logs`: on the mechanical item `ItemSpec::new("901", "Fix a word", Lane::Mechanical, None)`, `FixEvidence::github(H, &CommitStatus::new("suite", Failure, "GitHub check suite failed"), checks, logs)` is given these checks and logs:
   - checks: `CheckRun::new("suite", Failure, Some(4242), "https://github.com/o/r/actions/runs/4242/job/301")` and `CheckRun::new("lint\u{1b}[2K", Failure, None, "https://example.invalid/x")`;
   - logs: `&[(4242, "/w/.git/orq/github-ci-4242.log")]`.
   Its `reason()` is `Ci` and its `head()` is `H`. `FixPrompt::new(&item, P, &evidence, 1, 2).to_string()`:
   - starts with `You are the FIX session, with the GREEN role. Fix what CI reported at <H> on the checked-out branch: ci round 1 of 2.\n`;
   - contains `\n\nGitHub check suite failed at <H>: https://github.com/o/r/actions/runs/4242/job/301\nGitHub check lint[2K failed at <H>: https://example.invalid/x\nGitHub's CI log of Actions run 4242: /w/.git/orq/github-ci-4242.log (its failed steps, as gh run view 4242 --log-failed prints them; read it there; orq does not copy it)\n\nA fix changes product code`;
   - contains neither `Shipcraft's CI log` nor `shipcraft/ci is`.

Criteria 13 to 18 are `#[test]` functions in `crates/orq-cli/tests/run_github_ci.rs`, a new file, through the `orq` binary on item 901, the mechanical lane. They use `fixtures/run_support.rs`'s `Case`, the locked fixtures `shipcraft.toml`, `item-901-readme-word.md`, `status.txt`, `claude-green-result.json`, `pr-view-13-open-made.json` and `pr-view-13-merged.json`, and `serde_json`.
- `prepare(c, base, tree)` writes the project and the fakes:
  - The project gets the fixture `shipcraft.toml` with its `ci = "local"` line replaced by `base`, the item file, `README.md` (`teh word`) and `.gitignore`, committed on main. `refs/remotes/origin/main` points at that commit. With `tree`, a second commit on main replaces the line with `tree`.
  - The fake `shipcraft` answers `status` with `status.txt`. Its call `n` of `pr` prints `pr.out.<n>`, writes `pr.err.<n>` to stderr and exits with `pr.code.<n>`. `pr.out.<n>` is Shipcraft's line `shipcraft: waiting for GitHub shipcraft/ci and suite at 68d2538 (up to 1800 s)`.
  - The fake `claude` makes the mechanical change and commits it. On a prompt that starts `You are the FIX session` it keeps the prompt in `claude.fix-prompt.<n>`, appends a line to `README.md`, commits `fix: by the fake claude <n>` and prints the result. It counts every run in `claude.runs`.
  - The fake `codex` exits 97.
  - The fake `gh` records its calls and exits 97 on any call not listed here:
    - `pr view … --json number,state,headRefOid,mergeCommit,url`, call `n`: `view.json.<n>`;
    - `api repos/{owner}/{repo}/commits/<HEAD>/status?per_page=100`, call `n`: `status.json.<n>`;
    - `api repos/{owner}/{repo}/commits/<HEAD>/check-runs?check_name=suite&filter=latest&per_page=100`, call `n`: `checks.json.<n>`;
    - `run view 4242 --log-failed`: `runlog.out`, `runlog.err`, exit `runlog.code`.
    `<HEAD>` is the fixture head replaced by `git rev-parse HEAD`.
- Shipcraft's refusals are v2.99.0's (fact 1):
  - `SUITE_REFUSAL` is `shipcraft refused: PR #13 is not ready: GitHub check suite failed; review did not run`;
  - `TIMEOUT_REFUSAL` is `… CI was not green within 1800 s (suite pending); review did not run`;
  - `RECHECK_REFUSAL` is `… GitHub shipcraft/ci returned failure; review did not run`;
  each with Why `merging requires green CI and review on the latest PR commit` and Next `fix what the layer reported, commit and run shipcraft pr again`.
- `RECHECK` is `ci = "github"\nsuite_checks = ["suite"]`. `RECHECK_DESC` is `GitHub Actions (re-check)`. A failed run's `details_url` is `https://github.com/o/r/actions/runs/4242/job/301`. `LOG` is two lines in `--log-failed`'s shape, one of them holding `SECRET_TOKEN=***`.

13. `a_failed_suite_check_opens_a_ci_round_with_githubs_log`. The base is `RECHECK`:
   - `pr` 1 is refused with `SUITE_REFUSAL`, and `pr` 2 exits 0;
   - the statuses are `shipcraft/ci` `success` (`RECHECK_DESC`), then the same plus `shipcraft/review` `success`;
   - `suite`'s check runs are `completed`/`failure`, then `completed`/`success`;
   - `runlog` exits 0 with `LOG`.

   `orq run` exits 0 with empty stderr. Its stdout is exactly these lines, where `g` is HEAD~1 and `f` is HEAD:
   - the mechanical prefix up to `orq: pr #13 <U> at <g>`;
   - Shipcraft's quoted refusal;
   - `orq: ci failed at <g>: GitHub check suite failed (round 1 of 2)`;
   - `orq: fix started: claude (ci round 1 of 2) at <g>`, `orq: fix ended: exit 0`, `orq: fix committed at <f>`;
   - the second `shipcraft pr`'s lines and `orq: pr #13 <U> at <f>`;
   - `orq: ci passed at <f>: GitHub Actions (re-check); suite green`;
   - the review, wait, merged and done lines.

   No `ci passed` line names `<g>`. `claude.fix-prompt.1` contains choice 8's evidence lines with `<project>/.git/orq/github-ci-4242.log` and not `SECRET_TOKEN`. That file holds `LOG` exactly. The journal's fix rows are a start with `"reason":"ci"` and `"head":"<g>"` and an end `ok` with `"fix_commit":"<f>"`. gh read `suite`'s check runs twice and ran `--log-failed` once. Fails at RED: `ci passed at <g>` and no round.
14. `a_check_not_green_when_shipcraft_gave_up_is_a_ci_failure`. For each of three sets of `suite` check runs, `[in_progress]`, `[]` and `[completed/success, queued]`, the base is `RECHECK`, `pr` 1 is refused with `TIMEOUT_REFUSAL`, and the statuses are `shipcraft/ci` `success`. `orq run` exits 1, and its stdout ends with `orq: pr #13 <U> at <g>` and the quoted refusal: no `ci passed` line. Its stderr is the not-green refusal with Why `shipcraft/ci success, suite <pending|missing|pending>; …`. `claude.runs` is one run, there is no fix row, and there is no `--log-failed` call. Fails at RED: `ci passed`, then Shipcraft's refusal.
15. `a_failed_recheck_stops_without_a_fix_session`. The base is `RECHECK`, `pr` 1 is refused with `RECHECK_REFUSAL`, and the statuses are `shipcraft/ci` `failure` (`RECHECK_DESC`). `orq run` exits 1, its stdout ends with the quoted refusal, and its stderr is the red re-check refusal. `claude.runs` is one run, there is no fix row, and there is no `--log-failed` call. Fails at RED: item 015's round and `no CI record of Shipcraft`.
16. `the_ci_cap_in_recheck_mode_points_to_githubs_log`. As criterion 13, but `pr` 2 is also refused with `SUITE_REFUSAL`, and `suite` failed both times. Stdout is as criterion 13 up to `orq: shipcraft pr started: …` after the fix, then `orq: shipcraft pr ended: refused`, `orq: pr #13 <U> at <f>`, the quoted refusal and `orq: ci failed at <f>: GitHub check suite failed (round 2 of 2)`. Stderr is the GitHub CI cap refusal with `gh run view 4242 --log-failed`. Exit 1, and `claude.runs` is two runs. Fails at RED.
17. `a_failed_check_without_a_log_is_refused`, in two parts.
   - For each `shipcraft/ci` of `success`, `pending` and no status at all (the named checks are read whatever `shipcraft/ci` says, choice 7): as criterion 13's first PR, but `runlog` exits 1 with stderr `failed to get run log: log not found`. Stdout ends with `orq: ci failed at <g>: GitHub check suite failed (round 1 of 2)`. Stderr is `orq refused: gh run view failed`, `Why: exit 1: failed to get run log: log not found`, `Next: read the failed check on <U>, fix it on <branch> …`. Exit 1, `claude.runs` is one run, there is no fix row, and `.git/orq/github-ci-4242.log` does not exist.
   - A failed `suite` run whose `details_url` is `https://example.invalid/check/301` (no Actions run): stderr is `orq refused: no GitHub CI log at <g>`, `Why: GitHub check suite failed at <g>, and no failed check names a GitHub Actions run`, with the same Next. There is no `--log-failed` call and no fix row.
   Fails at RED.
18. `a_local_base_config_reads_shipcraft_ci_alone`, a control that passes at RED and at GREEN. The base is `ci = "local"` and the tree `RECHECK` (a later commit on main). `pr` 1 exits 0, and the statuses are `shipcraft/ci` `success` (`on this machine: CI passed`) and `shipcraft/review` `success`. `orq run` exits 0 with today's lines, `orq: ci passed at <g>: on this machine: CI passed` with no suffix among them. gh made no `check-runs` call: the base, not the tree, decides.

Criterion 19 is in `crates/orq-adapter-github/tests/gh_checks.rs` with criteria 6 to 11 and their fake gh, whose stdout is `test\tRun tests\tfailed\n` and exit 0. It is Unix only (`#[cfg(unix)]`, as the symlink cases of item 068 are). `<c>` is the case's folder and `<root>` is `<c>/git dir`.

19. `failed_log_never_writes_through_a_symlink`, in three parts:
   - `<root>/orq` is a symlink to the empty folder `<c>/elsewhere`: `failed_log(4242, <root>, "orq/github-ci-4242.log")` is `Err(Failed { what: "gh run view", detail: "cannot write <root>/orq/github-ci-4242.log: orq is a symlink" })`, `<c>/elsewhere` stays empty, and gh was not run: `gh.calls` is absent or empty (the folder is checked before gh runs).
   - `<root>/orq/github-ci-4242.log.tmp` is a symlink to `<c>/target`, which holds `keep\n`: the call is `Err(Failed { what: "gh run view", detail: "cannot write <root>/orq/github-ci-4242.log: orq/github-ci-4242.log.tmp is a symlink" })`, `<c>/target` still holds `keep\n`, and `<root>/orq/github-ci-4242.log` does not exist.
   - `<root>/orq/github-ci-4242.log` is a symlink to `<c>/target`, which holds `keep\n`: the call is `Ok(())`, `<c>/target` still holds `keep\n`, and `<root>/orq/github-ci-4242.log` is a regular file (not a symlink) holding `test\tRun tests\tfailed\n`.
   Fails at RED: the stub's `what` is empty.

At RED, criteria 1 to 17 and 19 fail and criterion 18 passes.

### Locked cases changed in place

None.

### Locked cases removed

None.

### Locked cases the change could affect

None is expected to fail. The ones that hold this change:
- every `orq run` case through the binary, byte for byte with its exit code, with fakes that exit 97 on any unexpected gh call (fact 4). Among them: `crates/orq-cli/tests/run_pr*.rs`, `run_fix.rs` (item 015: the CI round with `ci.log`, the CI cap and its `ci.log` Next, the review round), `run_shipped_fix*.rs`, `run_caps.rs`, `run_merge_wait.rs`, `run_pack.rs`, `run_resume*.rs`, `run_interrupt*.rs`, every other `run*.rs` and `queue*.rs`, and `json_snapshots.rs`. Each now reads its fixture `.shipcraft.toml` through git, `Status`, and makes no new gh or shipcraft call;
- `orq-core`'s `run_with_fixes.rs`, `run_pr.rs`, `run_resumable.rs`, `fix_prompt.rs` and `fix_types.rs`, whose fakes never call `with_github_ci` (`Status`, no new call), and `run_event_sites.rs` (fact 5);
- `orq-adapter-shipcraft`'s `shipcraft_fix.rs` (`ci_record`, `protected`) and `orq-adapter-github`'s `gh_cli.rs` and `gh_review.rs`;
- `orq-arch` whole (the blueprint, the panic block, the OS-specific scan, item 100's `run_checks_in_app.rs`);
- this file loads (`cargo test -p orq-adapter-item-files --locked`).

Which case covers which boundary:
- the mode's reading: 1 to 5, and 18 through the binary;
- the check runs' reading and the log's keeping: 6 to 11;
- the log's symlink guard and its rename (spec-04, item 068): 19;
- the prompt: 12;
- the round from a failed check to the merge: 13;
- not green at Shipcraft's limit: 14;
- the red re-check: 15;
- the cap: 16;
- no log: 17;
- `Status` byte for byte: the locked cases above.

## Limits and open points for later items (not tested here)

- L1: full mode (`ci = "github"` with no `suite_checks`) stays `Status`: a GitHub `shipcraft/ci` failure there opens item 015's round, which refuses with `no CI record of Shipcraft at <h>` because nothing wrote `runs.jsonl`. Reading it needs the Actions run that posted the status, which carries no link (the re-check posts no `target_url`). Open decision (d).
- L2: a named check whose failure comes only from a commit status (no check run), or from another app's check, has no Actions run. The round is refused `no GitHub CI log at <h>` (choice 8). No case builds it.
- L3: the replay cap (item 020) reads no status and keeps its text. A resume after a GitHub round replays its fix rows as today: the rows hold no mode.
- L4: orq reads the base's config at each judgement. If the base's config changes between `shipcraft pr` and the read, orq judges by the newer config. Shipcraft read the config it fetched, and the window is the length of one gh call.
- L5: `GhCli`'s deadline (short-class, item 078) bounds `gh run view`. A very large log that takes longer than the deadline is a timed-out read, refused as any port error.
- L6: the kept logs stay in `<git dir>/orq/` like the run lock and are never removed by orq. Each run's file is replaced by rename when the same run is read again. As item 068's Limits say of every guarded folder, a link put on `orq/` between the check and the open is not refused.
- L7: `orq status` and `orq pending` do not show a check's state. A CI failure in recheck mode waits for a person through the same refusals and caps as item 015's.
- L8: no case names two checks in `suite_checks` through the binary: the join of several failed names (`GitHub check a, b failed`), the `; <name> green` suffix per name and the Why's list per name are held by review only. A named check that is failed only through a commit status (no check run) is held by review too (L2).

## Expected size

19 new test cases (criteria 1 to 19), none changed or removed: 19, under the caps of 24 and 40. At RED, 18 fail and 1 passes (criterion 18, the control).

Product lines: fact 8 measured, at 35e11d8 on the amended interface, 562 code lines added and 5 removed, 809.28 at 1.44x:
- `orq-core` 317: `pr.rs` 136, `fix.rs` 128, `fixes.rs` 53;
- `orq-adapter-github` 130;
- `orq-adapter-shipcraft` 114;
- `orq-app` 1.

With `README.md` (+1) and `docs/specs/spec-04-cli.md` (+2, 2 changed lines), 565 added, 813.6 at 1.44x, under the 1,000-line split rule. The GREEN's size gate stops above 694 raw lines. Fact 6's first interface measured 567 at fda524a. Tests: 927 lines added (`run_github_ci.rs` 544, `gh_checks.rs` 235, `ci_mode.rs` 110, `fix_prompt_github.rs` 38) and one fixture line, for information only.
