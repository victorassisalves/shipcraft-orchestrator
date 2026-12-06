# Item 009: `orq run` slice 4, `shipcraft pr`, the CI and review results, and the merge click (0.1 Pilot)

Status: draft by Claude for the RED, revised after three reviews (contract, testability, interface). The owner decides before the RED: choice 4 (`shipcraft pr` is not stopped on a signal, reversing item 008's announcement), choice 5 (a status `error` is its own refusal, not a review round), choice 9 (the lines name `shipcraft merge <n>` before the button) and choice 15 (the clock lives in the entry crate). From the spec "item pipeline (0.1)", the spec "command line (0.1)", the roadmap's walking skeleton, item 002 (rounds tied to the SHA), items 006 to 008, item 004's `docs/agents/README.md` and samples, ADR-003, ADR-004 and ADR-009 with its amendment. Item 008 is merged on main (PR #13, 042d9f7); this item branches from there.

Item 007 stopped `orq run` at pr with a `next` line naming `shipcraft pr`. This item takes the run from there to done: it runs `shipcraft pr`, reads the PR, CI and review as facts, and waits for the owner's merge click. In 0.1 the run stops at the first CI failure or review with changes requested, as decided with the owner. Fix rounds and round caps are the roadmap's later idea "Reactions to PR, CI and review with a round cap". The plan's next items: 010, the mechanical lane; then the first real runs, where items of this repository are delivered through `orq run`.

## Discovery card

- Problem: after the lock closes, the user still runs `shipcraft pr` by hand, reads its long output to learn whether CI passed and the review approved, finds the PR's url, and watches GitHub for the merge. Nothing in orq knows a PR, a CI result, a review verdict or a merge commit. `Item::tracked` (item 002) has the states `Ci`, `Review`, `Merge` and `Fix`, but nothing feeds it.
- Success signal: in a temporary git repository with fake `shipcraft`, `codex`, `claude` and `gh`, `orq run <project> 002` goes from `main` through the RED and the GREEN to `shipcraft pr`, prints the PR's number and url, `ci passed` and `review approved` read from the commit statuses at the PR head, waits for the merge click, and ends with `orq: merged <sha>` and exit 0 once `gh` says MERGED. A review that requested changes ends with exit 1 and three lines that name the status's description, the PR's url and AGENTS.md's review round. A PR closed without a merge ends with exit 1. orq never merges: no fake records a `shipcraft merge`, `gh pr merge` or `shipcraft pr --merge` call.
- Out of this item: fix sessions, review rounds run by orq, round caps reached in a run, and the timer for a PR with no activity (the roadmap's later idea); the automatic merge of the ADR-009 amendment (off in a new project, never at Assisted); the mechanical lane (item 010); resume and the journal; GitHub Actions check runs (`ci`, `pr-title`), which are not commit statuses; streaming `shipcraft pr`'s output; a `--base` flag; `orq status`, `pending`, `answer`, `report` and `doctor`.
- Process for this item's own RED: as in items 006 to 008, the Codex RED sandbox denies writes under `.git` and denies `/bin/ps`, and may deny the network. The RED session writes the tests, fixtures and stubs and stops. The stubs include the new crate `orq-adapter-github` with its manifest (`serde_json = "1"`, already in `Cargo.lock` through `orq-adapter-agent`) and its line in `architecture/blueprint.toml`, so the architecture test keeps passing, and `Cargo.lock`, which gains the new workspace member (CI runs `--locked`). The session the user talks to runs `shipcraft red` and the commit outside the sandbox, as AGENTS.md's handover steps say.

## Measured for this item

Checked on 2026-12-06 with gh 2.102.0 and Shipcraft 2.97.0 on macOS, with read-only `gh` commands against this repository's existing PRs. Nothing was written to GitHub. Each fact is tagged by where it comes from.

1. Live. `gh pr view 13 --json number,state,headRefOid,mergeCommit,url` printed one line of JSON and a newline: `{"headRefOid":"68d2538787714139583150e290eeaac5d4742506","mergeCommit":{"oid":"042d9f72856b2055767864d16ee947dea750d7c3"},"number":13,"state":"MERGED","url":"https://github.com/victorassisalves/shipcraft-orchestrator/pull/13"}`. The merge commit is main's squash commit 042d9f7. `gh pr view item/008-ctrl-c` (the PR's branch) printed the same line.
2. Live. The open PR 5 (release-please, not touched): `{"headRefOid":"fb011fee7a2bf9c59a136c06f654eb37173f694c","mergeCommit":null,"number":5,"state":"OPEN","url":"https://github.com/victorassisalves/shipcraft-orchestrator/pull/5"}`.
3. Live. A branch with no PR: `gh pr view nonexistent-branch-xyz --json …` exited 1, printed nothing on stdout, and printed exactly `no pull requests found for branch "nonexistent-branch-xyz"` and a newline on stderr.
4. Live. `gh api repos/{owner}/{repo}/commits/<sha>/status` (the combined status) returns `state`, `statuses`, `sha`, `total_count`, `repository`, `commit_url` and `url`. Each status has `context`, `state`, `description`, `target_url` (null here), `created_at`, `updated_at`, `id`, `node_id`, `url` and `avatar_url`. At 68d2538 (PR 13's head): `state` `success`, `shipcraft/ci` `success` with `on this machine: CI passed`, and `shipcraft/review` `success` with `on this machine: APPROVE, Blocking 0 (codex)`. `?per_page=100` gives the same shape.
5. Live. Every commit of PRs 7, 8 and 10 to 13 was read. Statuses exist only on commits where `shipcraft pr` ran. Seven heads had `shipcraft/review` `failure` with `shipcraft/ci` `success`: d3ac435 and b858b24 (PR 13), ce87472 and 6571102 (PR 8), ab0a0a7 (PR 10), ee7c2af and c269bad (PR 11), with descriptions `on this machine: CHANGES REQUESTED, Blocking N (codex)` for N = 1, 2 or 3. In four of the six item PRs the first review requested changes, so the stop of choice 6 is the common path. No commit has a `shipcraft/ci` failure. Every other commit answered `{"state":"pending","statuses":[],…,"total_count":0,…}`.
6. Live. A well-formed id that is no commit (forty `0`s) also answered `pending` with no statuses and exit 0. So "pending with no statuses" cannot tell a commit with no result from a commit GitHub does not know, and the combined `state` is not a fact orq can use.
7. Live, item 004's samples (`docs/agents/samples/shipcraft-pr-approve.txt` and `shipcraft-pr-changes-requested.txt`, stdout and stderr captured together). An approval exits 0 and ends with `shipcraft: shipcraft/ci success: on this machine: CI passed`, `shipcraft: shipcraft/review success: on this machine: APPROVE, Blocking 0 (codex)` and `shipcraft: PR #7 ready: enabled layers passed; merge with `shipcraft merge 7`.`. Changes requested exit 1 with `shipcraft: shipcraft/review failure: on this machine: CHANGES REQUESTED, Blocking 1 (codex)` and the three lines `shipcraft refused: PR #8 is not ready: review requested changes`, `Why: merging requires green CI and review on the latest PR commit`, `Next: fix what the layer reported, commit and run shipcraft pr again`. Which stream carries the refusal was not measured: the samples merge both.
8. Read from the strings of the Shipcraft 2.97.0 binary, not run. The usage line `shipcraft pr [--title <t>] [--body <file>] [--merge]`. Other descriptions Shipcraft can publish: `on this machine: CI refused (shipcraft pr output says why)`, `on this machine: shipcraft ci failed (exit code …`, `on this machine: review error (…`, `on this machine: review in progress (…` and `on this machine: verdict from … reused (same file versions)`. The last has no `Blocking N`. What `shipcraft pr` uses as the title without `--title`, and whether `--title` and `--body` change an existing PR, were not found and not run.
9. Live. In PRs 11, 12 and 13 the title equals the subject of the GREEN commit, the first commit after the RED commit (for example `feat(cli): orq run starts the GREEN and stops at pr once the lock is closed`). The `pr-title` workflow checks Conventional Commits with `amannn/action-semantic-pull-request@v5` and its defaults; its comment says the squashed title becomes main's commit, which release-please reads (BDR-001 ER-2).
10. Read, not run: GitHub's hosted Ubuntu runners ship the GitHub CLI. Item 006's test `PATH` ends in `/usr/bin:/bin`, so a test that let orq run `gh` without a fake could reach a real `gh` in CI.
11. Live, on this Mac, in a throwaway folder under the scratch folder, deleted afterwards. With `PATH` holding only a folder with a symlink to the `git` found on `PATH` (`/usr/bin/git`, git 2.54.0, Apple's shim), and the environment otherwise empty but `HOME`, `XDG_CONFIG_HOME` and `GIT_CEILING_DIRECTORIES`, `git init -b main`, `git config`, `git add --all`, `git commit`, `git rev-parse HEAD` and `git status` all worked, and a `post-commit` hook (`#!/bin/sh`) in `core.hooksPath` ran. So the binary cases' `PATH` of `<case root>/bin:<case root>/tools` (see the test rules) needs nothing from `/usr/bin` for git. On Linux the symlink points to the real git.
12. Live. Shipcraft posts each review as a PR comment starting `**shipcraft: review executed by codex, on this machine**`, with the verdict, the head and `Blocking: N`, and a second comment kind, `**shipcraft: measurements for branch …**` (PRs 8 and 13). No comment holds a CI log. The CI log is local: both samples of fact 7 say `all of it: .git/shipcraft/output/ci.log`, and that file exists in this checkout.
13. Live. `gh api repos/{owner}/{repo}/branches/main/protection` answers 404 `Branch not protected`, and `gh api repos/{owner}/{repo}/rulesets` answers `[]`. So GitHub's merge button checks neither `shipcraft/ci` nor `shipcraft/review`. Read, not run: `shipcraft merge` checks both (fact 7's refusal: `merging requires green CI and review on the latest PR commit`, and the approval's `merge with `shipcraft merge 7``).
14. Read from the strings of the Shipcraft 2.97.0 binary and from `.shipcraft.toml`'s comments, not run. A review error has its own remedy, not a review round: `review fails closed: without a well-formed verdict there is no approval, and shipcraft retries only a "Please retry" failure` and `see reviewer output above; change the reviewer or timeout once, then escalate`. A review failure says `fix what the review reported (the PR comment)`. `.shipcraft.toml` allows each layer to be `local`, `github` or `off` ("it does not run and shipcraft merge does not require it"); this repository sets both to `local`.

No closed-without-merge PR exists in this repository, so its JSON is made for this item (see Samples).

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. A new core function, `run_pr`, runs the whole slice: item 007's `run_green` steps up to the lock-closed fact, then `shipcraft pr`, the facts, and the merge wait. `run_green` and `GreenPorts` do not change, and every `orq-core` case of items 006 and 007 keeps passing. `run_pr` does not call `run_green`: `run_green` prints `orq: stopped at pr: …` and its `next` line, and the entry point must not filter lines. How they share code is the GREEN's choice, as in item 007 choice 2. `orq run` calls `run_pr`; after this item only tests call `run_green`.
2. The title is `feat: item <id>, <item title>`, for example `feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)`. It is passed with `--title`, so it never depends on Shipcraft's default (fact 8). Reasons: with squash, the title becomes main's commit and release-please's changelog line (fact 9); it must be Conventional Commits for the `pr-title` check, which orq cannot see; and it should come from the item the owner wrote, not from the writer. The GREEN commit's subject (fact 9) is not used: in row (b) of item 007 it is orq's own `feat: GREEN for item <id>`, which would land in the changelog, and a claude GREEN may write any subject. `feat` fits every item `orq run` takes in 0.1: the mechanical lane is refused, and orq never passes `shipcraft red --fix`. The owner can still edit the title on GitHub before the click.
3. The body is passed with `--body <file>`. The text is exactly `Item <id>: <item title>`, an empty line, `Item file: <path>`, and `Opened by orq run on <branch>. orq never merges; the owner does (ADR-009).`, with a newline after each line. `ShipcraftCli` writes it to a new folder under `std::env::temp_dir()`, outside the project, and removes the folder after `shipcraft pr` ends, unless orq is interrupted: the watcher then exits at once (item 008), no destructor runs, and the folder stays, which is right, since `shipcraft pr` may still be running and reading it (choice 4). Reason: a file in the working tree would make the tree dirty and could be committed; the core does no I/O (ADR-004).
4. `shipcraft pr` runs in orq's own process group, like `git` and `shipcraft red`, and orq captures its output. orq gives it no timeout: Shipcraft has its own (`ci_timeout = 1800`, `[review] timeout = 1200`). This reverses item 008's line 5 ("item 009 adds their stop to the watcher this item builds") and its Limits line "Item 009 must add the stop of its own long-running children (for example `shipcraft pr`) to the watcher"; the owner decides it before the RED. Reasons: a terminal's Ctrl-C and a closed terminal's SIGHUP reach the whole foreground group, `shipcraft pr` and its CI and review children included. A SIGTERM sent to orq alone leaves `shipcraft pr` running: it may still push, run CI and a Codex review (an agent session, up to 1200 s, 58k to 85k tokens per review in PRs 8 and 13's review comments), publish both statuses and post its review comment after orq exits. It never merges and adds no commit. Stopping it needs item 005's group handling in a second adapter, left to a later item.
5. Facts, never words. After `shipcraft pr` ends (exit 0 or a Shipcraft refusal), orq reads the PR by its branch with `gh pr view <branch> --json number,state,headRefOid,mergeCommit,url`, then the commit statuses at the PR head with `gh api repos/{owner}/{repo}/commits/<sha>/status?per_page=100`. orq reads only the contexts `shipcraft/ci` and `shipcraft/review`, the first of each in the list. Each status's own `state` is the fact: `success` passes, `failure` does not (item 002's "not approved, a Blocking finding" for the review, a failing suite for CI), `error` is no verdict (Shipcraft could not judge: a review timeout, a CI that refused to run, fact 14), and `pending` or a missing context is no result. An `error` reports nothing to the `Item` and gets its own refusal, whose Next line follows Shipcraft's own remedy, not a review round: AGENTS.md says only Blocking findings open one. The description is shown, never parsed: "Blocking N" is not in every description (fact 8), and Shipcraft is the judge (ADR-003). The combined `state` is never used (fact 6).
6. The table. orq goes on to the merge wait only when Shipcraft and the facts both say yes, and stops on whichever says no. When a fact says no, the refusal names the fact; otherwise Shipcraft's refusal is the run's refusal, verbatim.

    | `shipcraft/ci` | `shipcraft/review` | `shipcraft pr` exit 0 | `shipcraft pr` refused |
    |---|---|---|---|
    | success | success | (w) the merge wait | Shipcraft's refusal, verbatim |
    | failure | any | (c) orq's CI refusal | (c) orq's CI refusal |
    | error | any | (ce) orq's CI error refusal | (ce) orq's CI error refusal |
    | success | failure | (r) orq's review refusal | (r) orq's review refusal |
    | success | error | (re) orq's review error refusal | (re) orq's review error refusal |
    | pending or missing | any | orq's "no shipcraft/ci result" | Shipcraft's refusal, verbatim |
    | success | pending or missing | orq's "no shipcraft/review result" | Shipcraft's refusal, verbatim |

    Before the table, the PR must exist, be open, and have the local HEAD as its head (choice 7). A PR that does not exist after a refusal gives Shipcraft's refusal, verbatim; after exit 0, orq's refusal.
    Whenever Shipcraft refused and orq returns another refusal (the table's cells, or any refusal of choice 7 and of a gh read before the wait), Shipcraft's refusal is shown first on stdout, quoted: `orq: shipcraft pr refused:`, then one line `orq: > <line>` per line, with item 007 choice 9's rules for control characters. This narrows ADR-003's "a Shipcraft refusal is shown verbatim" and item 006's pass-through on purpose, for 0.1: when a fact (CI or review at the PR head) says no, orq's refusal is the run's refusal, because it names the status, its description, the PR's url and AGENTS.md's round, as decided with the owner. Shipcraft's refusal is then shown in full on stdout, line by line after `orq: > `, with control characters dropped, so ADR-003's "shown" is met on stdout, not on stderr. Where no fact disagrees, Shipcraft's refusal is the run's refusal, byte for byte. stderr keeps one three-line refusal (spec-04). The PR names this reading of ADR-003.
7. The PR head must be the local HEAD, the commit whose lock closed. `run_pr` reads `history.head()` after the lock-closed fact and parses it with `Sha::parse` (item 007's Limits); a head that does not parse is refused. A PR whose `headRefOid` differs is refused: CI and review judged another commit. A PR that is already MERGED or CLOSED right after `shipcraft pr` is refused too.
8. Item 002's state machine is fed with the facts, as `Item::tracked(Lane::Behavior, Caps { ci: 2, review: 2 })` (item 007 choice 12): `Report::Head(head)` moves pr to ci; `Report::Ci { sha: head, passed }` with success moves to review and with failure to fix; `Report::Review { sha: head, approved }` likewise to merge or fix; `apply(Fact::Merged)` moves merge to done. An `error`, a pending or a missing status reports nothing. After a Shipcraft refusal with both successes, the review's success is printed but not reported, so the `Item` never reaches merge on a refused PR. In 0.1 the run stops in fix after the first failure, below both caps. A new head seen in the wait reports `Head(new)`, which moves merge back to ci, and the run stops. The `Item` stays inside `run_pr`; no test observes it.
9. Merge by the owner only (ADR-009 amendment: automatic merge is off in a new project and never allowed at Assisted). orq never runs `shipcraft merge`, `gh pr merge` or `shipcraft pr --merge`, and the gh adapter has no write command. orq's lines point the owner to `shipcraft merge <n>` first and GitHub's button second: main has no branch protection (fact 13), so the button checks no status, while `shipcraft merge` re-checks both at the PR head. The owner typing `shipcraft merge <n>` is the owner's act, as a click is. The line first planned for this item said "waiting for your merge click on <url>"; this wording is an owner decision before the RED.
10. The wait. orq prints its waiting line, then reads the PR by number with `gh pr view <number> --json number,state,headRefOid,mergeCommit,url`, first at once, then after each sleep of `poll`. The command line passes 30 s: 120 reads an hour, well under GitHub's 5000 an hour, and the run ends within 30 s of the click. The sleep goes through a new `Clock` port, so core tests never sleep and the binary's cases end on their first read. There is no wait limit: a merge click may take days, and Ctrl-C ends the wait (choice 13). Each read:
    - MERGED with a merge commit and the recorded head: `Merged`, done, exit 0.
    - MERGED with no merge commit yet: not a fact; sleep and read again.
    - MERGED at another head: refused; orq read no CI or review for that head.
    - CLOSED: refused, exit 1.
    - OPEN with another head: someone pushed. `Head(new)` is reported and the run is refused: the statuses orq read are stale.
    - OPEN with the recorded head: sleep and read again.
    - `Failed`: a line `orq: <what> failed: <detail>; reading again in <poll> s`, then sleep and read again. The fifth failed read in a row is refused. `Missing` and `Refused` are refused at once. A network blip should not end a wait of hours, and a gh that stays broken should not loop forever.
11. Every refusal orq writes after `shipcraft pr` started and before the waiting line gets one Next line, not item 006's recovery, because the branch may already be pushed with an open PR, and `git branch -D` would not undo that: `Next: check gh pr view <branch> (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on <branch> again and merge the PR yourself`. Port errors keep item 006 choice 17's what and Why lines (`<program> is not installed or not on PATH`, `<what> failed`) with this Next line. Refusals in the wait have their own Next lines (Behavior). Refusals before `shipcraft pr` are item 007's, unchanged.
12. The gh adapter is a new crate, `orq-adapter-github`, with `GhCli` (ADR-004: one crate per outside system). It runs the program given by `with_program`, or `gh` from PATH, in the project folder, with standard input `/dev/null`. Its environment is orq's (or the one given by `with_environment`) minus every `GIT_*` variable, plus `GIT_CEILING_DIRECTORIES` set to the canonical parent of the canonical project (gh runs git to find the repository), plus `GH_PROMPT_DISABLED=1`. `GH_TOKEN`, `GITHUB_TOKEN`, `GH_HOST` and `GH_REPO` pass through unchanged: gh reads its own token, and Shipcraft reads `GH_REPO` and `GH_HOST` too (fact 8's strings). No token is ever in argv or in an error orq writes. JSON is parsed only in this crate (ADR-003, ADR-004), with `serde_json`. The blueprint's adapters layer gains `orq-adapter-github`; the PR names ADR-004. The crate is named after the outside system, GitHub, as the blueprint's comment "one crate per outside system" allows; `orq-adapter-item-files` is the precedent for a name that is neither the port nor the tool. A failed `gh` gives the detail of `orq-adapter-git`'s rule: `exit <code>` or `ended by a signal`, then `: <last non-blank line of stderr, else of stdout>` when there is one.
13. Ctrl-C. The watcher of item 008 learns two more progress lines: `orq: shipcraft pr started: …` (the PR stage) and `orq: pr #<n> <url> at <sha>` (the PR's number and url). From the PR stage on, it writes a new core refusal, `interrupted_pr_refusal`, instead of `interrupted_refusal`, whose Next line would point to `git branch -D` and whose Why line would say only that no agent session ran. Exit codes stay 128 + the signal's number. `interrupted_refusal` does not change.
14. Existing tests. `orq run` now goes on past the closed lock, so two locked cases of item 007 observe a different end, and this item's intent says so (item 007 choice 13 announced it). Read from `crates/orq-cli/tests/run_green.rs`:
    - AC 13, `claude_green_commits_and_closes_lock_then_stops_at_pr`, and AC 14, `codex_green_files_are_committed_and_hook_closes_lock_then_stops_at_pr`, share `prepare`, `expected` and `closed`. Their fake `shipcraft` answers anything but `status` and `red` with `*) exit 97`. So `shipcraft pr` now exits 97 with nothing on stderr, `ShipcraftCli` gives `Failed { what: "shipcraft pr", detail: "exit 97" }`, and orq exits 1 with `orq refused: shipcraft pr failed`, `Why: exit 97` and choice 11's Next line. No `gh` read happens after a `Failed` `shipcraft pr` (choice 6 needs exit 0 or a refusal).
    - What breaks: exit 0, the empty stderr, the last two stdout lines (`stopped at pr` and `next`), and `shipcraft.calls` (it gains the `pr` call). What still holds: the branch, the three commits and their subjects, the lock's bytes, the clean tree (the body file is outside it), `codex.runs`, `claude.runs`, and, for AC 14, the GREEN file in `HEAD~1`.
    - So this item's RED changes AC 13 and AC 14 in place, keeping their names, as criterion 22 says. Their names still say `then_stops_at_pr`; that mismatch is accepted, as item 007 accepted it for item 006's cases. `prepare` also installs a fake `gh` that records its call and exits 97, so a wrong GREEN that reads GitHub after a failed `shipcraft pr` meets a fake, never the real `gh` of fact 10.
    - `run_red.rs` (AC 26, AC 27, AC 28), `run_red_outside.rs`, `run_interrupt.rs`, `run_interrupt_blocked.rs`, `run_interrupt_startup.rs`, `run_dry_run.rs` and `short_flags.rs` end before `shipcraft pr` and stay valid (read: none of them reaches a closed lock). Every `orq-core` case stays valid: `run_green`, `run_red` and `interrupted_refusal` do not change.
    - Item 007's fact 1 measured that a new RED may change a test file of a closed lock in place, and its fact 8 that Shipcraft's CI accepts that. Renaming a case was not tried, so no case is renamed.
15. Ports. New port methods come only as new traits, each never gaining a required method: `ShipcraftPr` (`shipcraft pr`), `Hosting` (the PR and the commit statuses) and `Clock` (sleep only: no behavior here needs the time, and docs/architecture.md adds a port's methods when a behavior needs them). `run_pr` takes a `PrPorts` built from a `GreenPorts` and the three new ports (four references), so no constructor goes past clippy's limit of seven. `ShipcraftCli` implements `ShipcraftPr`. `statuses` belongs to `Hosting`: it reads what the hosting stores on a commit, whoever published it; ADR-004's CI port stays for running or reading a CI system itself, and Shipcraft runs CI in 0.1 (`[execution] ci = "local"`). The command line implements `Clock` with `std::thread::sleep`, as an accepted exception to "an entry point adds no behavior": a clock has no outside system and so no adapter crate, and the core reaches the outside only through ports (docs/architecture.md), so a `SystemClock` in the core would break the core's own rule. The board and the MCP server will reuse it from `orq-cli` or move it to an adapter crate then; the PR names ADR-004 for it. `Sha` gains `as_str`, additive, so the core can write a SHA into a line and hand it to the gh adapter.
16. Types that will grow (`PrPorts`, `PrRun`, `PullRequest`, `CommitStatus`) have private fields, a constructor where a fake needs one, and accessors. `PrState` and `StatusState` are `#[non_exhaustive]`.
17. Text from a port is made safe in the core. The core writes a status's description and a PR's url, in progress lines and in refusals, with every control character but a tab dropped (item 007 choice 9's `shown_line` rule), whatever the `Hosting` port returned. Reason: the watcher parses progress lines (`orq: branch … created from main`, and now the lines of choice 13), so a description holding `\norq: branch x created from main` must not forge one. `GhCli` drops them too (criterion 14), as defense in depth.

## Behavior

### `run_pr` (`orq-core`)

`run_pr(project, item, base, timeout, poll, &ports, progress)` runs these steps in order. The first refusal ends the run and returns `Err`.

1. Item 007's `run_green` steps 1 to 11, with the same calls, refusals and progress lines, then `GreenCommitted` and the line `orq: green committed: lock <lock> closed`. `run_green`'s `orq: stopped at pr: …` and `orq: next: …` lines are not printed.
2. `head = history.head()`; its error is refused as item 007 choice 11 says. `Sha::parse(head)` `None` gives `orq refused: HEAD of <branch> is not a commit id: <head>`, `Why: orq reads CI and review only for a full commit id`, with item 006's recovery Next line (`shipcraft pr` has not run).
3. Progress `orq: shipcraft pr started: <title>` (choice 2). `shipcraft_pr.pr(<title>, <body>)` (choice 3).
    - `Ok(())`: progress `orq: shipcraft pr ended: exit 0`.
    - `Err(Refused(r))`: progress `orq: shipcraft pr ended: refused`; `r` is kept.
    - `Err(Missing { .. })` or `Err(Failed { .. })`: refused with item 006 choice 17's what and Why lines and choice 11's Next line. No `ended` line, no `gh` read.
4. `hosting.pull_request(<branch>)`. An error is refused as in step 3's last bullet. `Ok(None)`: after a refusal, `r` is returned unchanged; after exit 0, `orq refused: no PR for <branch> after shipcraft pr`, `Why: shipcraft pr exited 0, and gh pr view <branch> found no PR`, choice 11's Next line.
5. The PR must be OPEN: otherwise `orq refused: PR #<n> for <branch> is <merged|closed>, not open`, `Why: orq waits for the merge only on an open PR whose CI and review it read`, choice 11's Next line. Its head must equal the step 2 head: otherwise `orq refused: PR #<n> head <pr head> is not HEAD <head> of <branch>`, `Why: orq reads CI and review only for the commit whose lock closed`, choice 11's Next line. Then report `Report::Head(head)` and progress `orq: pr #<n> <url> at <head>`.
6. `hosting.statuses(head)`; an error is refused as in step 3's last bullet. `ci` is the first status with context `shipcraft/ci`, `review` the first with `shipcraft/review`. Then choice 6's table, in this order:
    - `ci` failure: report `Report::Ci { sha: head, passed: false }`; the refusal (c): `orq refused: shipcraft/ci did not pass on PR #<n>`, `Why: shipcraft/ci is failure at <head>: <description>`, `Next: read .git/shipcraft/output/ci.log (Shipcraft's CI log), fix the failure on <branch> as AGENTS.md says (a behavior fix takes a new RED and GREEN), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>; orq run does not run fix rounds yet`.
    - `ci` error: report nothing; the refusal (ce): `orq refused: shipcraft/ci ended in error on PR #<n>`, `Why: shipcraft/ci is error at <head>: <description>`, `Next: read .git/shipcraft/output/ci.log, fix what made CI refuse, then run shipcraft pr on <branch> again and merge it yourself with shipcraft merge <n>; orq run does not run fix rounds yet`.
    - `ci` pending or missing: after a refusal, `r` unchanged; after exit 0, `orq refused: no shipcraft/ci result on PR #<n> at <head>`, `Why: shipcraft pr exited 0, but shipcraft/ci is <pending|missing> at <head> (orq 0.1 needs that layer to run on this machine)`, choice 11's Next line.
    - `ci` success: report `Report::Ci { sha: head, passed: true }`, progress `orq: ci passed at <head>: <description>`.
    - `review` failure: report `Report::Review { sha: head, approved: false }`; the refusal (r): `orq refused: shipcraft/review did not approve PR #<n>`, `Why: shipcraft/review is failure at <head>: <description>`, `Next: read the review on <url> and start a review round on <branch> as AGENTS.md says (only Blocking findings open one: a new RED, then a GREEN), then run shipcraft pr on <branch> and merge it yourself with shipcraft merge <n>; orq run does not run review rounds yet`.
    - `review` error: report nothing; the refusal (re): `orq refused: shipcraft/review ended in error on PR #<n>`, `Why: shipcraft/review is error at <head>: <description>`, `Next: run shipcraft pr on <branch> again (Shipcraft runs the review again); if it errors again, change the reviewer or the timeout as Shipcraft says, then merge it yourself with shipcraft merge <n>; orq run does not run review rounds yet`.
    - `review` pending or missing: as for `ci`, with `shipcraft/review`.
    - `review` success: progress `orq: review approved at <head>: <description>`; after exit 0, report `Report::Review { sha: head, approved: true }`.
    - After a refusal of `shipcraft pr` with both successes: `r` unchanged.
    `<state>` is `pending` or `missing`. `<description>` and `<url>` are written with choice 17's rule. Whenever `r` exists and the refusal `run_pr` returns is not `r` (refusals (c) and (r), and every refusal of steps 4 to 6 that orq writes, a port error included), progress first gets `orq: shipcraft pr refused:` and one `orq: > <line>` per line of `r`'s text (choice 6), right before the refusal is returned. So Shipcraft's words are never lost, also when gh fails after a refusal. A `Refused` from `Hosting` is returned unchanged in steps 4 to 7 (`GhCli` never gives one).
7. The wait (choice 10). Progress `orq: waiting for your merge of PR #<n> (shipcraft merge <n>, or the button on <url>); orq never merges`. Then loop: `hosting.pull_request_number(<n>)`, then:
    - MERGED, merge commit `m`, head equal to `head`: `apply(Fact::Merged)`; progress `orq: merged <m>` and `orq: done: item <id>`; return `Ok(PrRun)`.
    - MERGED, merge commit `m`, another head `x`: `orq refused: PR #<n> was merged at <x>, not at <head>`, `Why: orq read shipcraft/ci and shipcraft/review at <head> only`, `Next: check the statuses of <x> on <url> and main after the merge commit <m>`.
    - CLOSED: `orq refused: PR #<n> was closed without a merge`, `Why: gh pr view <n> says CLOSED and gives no merge commit`, `Next: reopen it at <url> and merge it yourself with shipcraft merge <n>, or start the item over as AGENTS.md says; orq run does not resume`.
    - OPEN with another head `x`: report `Report::Head(x)`; `orq refused: PR #<n> has a new head <x> while orq waited`, `Why: shipcraft/ci and shipcraft/review were read at <head>, and nothing has judged <x> yet`, `Next: run shipcraft pr on <branch> to judge <x>, then merge it yourself with shipcraft merge <n>`.
    - OPEN with `head`, or MERGED with no merge commit: `clock.sleep(poll)`, read again.
    - `Err(Failed { what, detail })`: the count of failed reads in a row goes up by 1 (any successful read sets it to 0). Below 5: progress `orq: <what> failed: <detail>; reading again in <poll seconds> s`, `clock.sleep(poll)`, read again. At 5: `orq refused: <what> failed 5 times in a row while orq waited`, `Why: <detail>`, and the wait's Next line.
    - `Err(Missing { program })`: `orq refused: <program> is not installed or not on PATH`, `Why: orq run starts <program> and could not find it`, and the wait's Next line. `Err(Refused(t))`: `t` unchanged.
    The wait's Next line: `Next: PR #<n> stays open at <url>; merge it yourself with shipcraft merge <n> once you checked it; orq run does not resume`.

The progress lines of a codex RED that left files and no lock, a claude GREEN that committed itself, and an approved PR merged on the first wait read, in order (the item 007 lines up to the closed lock, then this item's):

```text
orq: item <id>: <title>
orq: branch item/<id>-<slug> created from main
orq: red started: codex (gpt-6.1-sol, effort medium)
orq: red ended: exit 0
orq: shipcraft red: locked .shipcraft/locks/66a3beb6a1da.json
orq: commit: test: RED for item <id>
orq: red committed: lock .shipcraft/locks/66a3beb6a1da.json
orq: green started: claude
orq: green ended: exit 0
orq: green committed: lock .shipcraft/locks/66a3beb6a1da.json closed
orq: shipcraft pr started: feat: item <id>, <title>
orq: shipcraft pr ended: exit 0
orq: pr #13 https://github.com/victorassisalves/shipcraft-orchestrator/pull/13 at <head>
orq: ci passed at <head>: on this machine: CI passed
orq: review approved at <head>: on this machine: APPROVE, Blocking 0 (codex)
orq: waiting for your merge of PR #13 (shipcraft merge 13, or the button on https://github.com/victorassisalves/shipcraft-orchestrator/pull/13); orq never merges
orq: merged 042d9f72856b2055767864d16ee947dea750d7c3
orq: done: item <id>
```

A codex GREEN adds item 007's `orq: commit: feat: GREEN for item <id>` line. These lines are checked as an exact list. A successful run calls `head` three times, `shipcraft pr` once, `pull_request` once, `statuses` once, and `pull_request_number` at least once.

### `interrupted_pr_refusal` (`orq-core`)

`interrupted_pr_refusal(signal, branch, pr)` returns `Refusal::new("orq", "orq run was interrupted", <why>, <next>)`. Pure: it reads nothing.

- `pr` = `Some((n, url))`: `Why: orq got <signal> after shipcraft pr opened PR #<n>`, `Next: PR #<n> stays open at <url>; merge it yourself with shipcraft merge <n> once shipcraft/ci and shipcraft/review pass at its head, or start a review round as AGENTS.md says; orq never merges`.
- `pr` = `None`: `Why: orq got <signal> while shipcraft pr ran on <branch>`, `Next: check whether shipcraft pr still runs and gh pr view <branch>, then run shipcraft pr on <branch> again and merge the PR yourself`.

### The ports' adapters

- `GhCli` (new crate `orq-adapter-github`), with choice 12's program, folder, standard input and environment:
  - `pull_request(branch)`: a `branch` that is empty or starts with `-` is `Failed { what: "gh pr view", detail: "not a branch name: <branch>" }` without running gh. Otherwise `gh pr view <branch> --json number,state,headRefOid,mergeCommit,url`. Exit 1 whose stderr starts with `no pull requests found for branch ` is `Ok(None)` (fact 3).
  - `pull_request_number(number)`: `gh pr view <number> --json number,state,headRefOid,mergeCommit,url`. A PR that does not exist is `Failed`.
  - Both parse stdout as one JSON object: `number` a positive integer; `state` exactly `OPEN`, `CLOSED` or `MERGED`; `headRefOid` a `Sha`; `mergeCommit` null or an object whose `oid` is a `Sha`; `url` starting with `https://`, with no whitespace or control character. Anything else is `Failed { what: "gh pr view", detail }` naming what was wrong.
  - `statuses(sha)`: `gh api repos/{owner}/{repo}/commits/<sha>/status?per_page=100` (gh fills `{owner}/{repo}` from the project's remote). stdout is one JSON object whose `sha` must equal `sha` (case ignored) and whose `statuses` is an array. Each entry gives a `CommitStatus`: `context` a string; `state` exactly `success`, `failure`, `error` or `pending`; `description` a string or null (null is empty), with every control character dropped. Anything else is `Failed { what: "gh api", detail }`. Entries keep the API's order.
  - Any other nonzero exit, or a signal, is `Failed { what, detail }` with choice 12's detail: `exit <code>` or `ended by a signal`, then `: <last non-blank line of stderr, else of stdout>` when there is one (`orq-adapter-git`'s rule). A program that cannot be found is `Missing { program }`.
  - It never runs a gh command that writes.
- `ShipcraftCli` implements `ShipcraftPr`: writes the body (choice 3), runs `shipcraft pr --title <title> --body <file>` in the project with standard input `/dev/null`, and removes the body's folder. Exit 0 is `Ok(())`. Exit 1 with a `shipcraft refused: ` refusal on stderr, or else on stdout, is `Refused` with that text from its first line to the end of that stream. This is a new rule for `pr` (fact 7: the stream was not measured); `red` keeps reading its refusal from stderr only. Any other end is `Failed { what: "shipcraft pr", detail }` with choice 12's detail (`orq-adapter-git`'s rule: `exit <code>` or `ended by a signal`, then `: <last non-blank line of stderr, else of stdout>` when there is one), so `exit 97` when both streams are empty. This differs on purpose from the older `exited with N; stderr: …` of `status` and `red`, which stay unchanged. A body that cannot be written is `Failed` and `shipcraft pr` does not run.
- `GitCli` and `AgentCli` do not change.

### The command line

- `orq run <project> <item>` builds item 008's adapters plus `GhCli::new(<project>)` and a clock that calls `std::thread::sleep`, and calls `run_pr` with the base `main`, 60 minutes for each session and a poll of 30 s. It prints each progress line on stdout as it comes and exits 0 on `Ok`. On `Err` it prints the refusal on stderr and exits 1.
- The watcher (item 008) also keeps the PR stage and the PR's number and url from the lines of choice 13. A signal after `orq: shipcraft pr started:` writes `interrupted_pr_refusal(<name>, <branch>, <pr>)`; before it, `interrupted_refusal` as today. The exit codes, the gate between the watcher and the main thread, and the 1 s write bound do not change.
- `--dry-run`, `--version`, the usage errors and the usage line do not change.

### Limits and open points for later items (not tested here)

- The full live check is the first dogfood run: the next item of this repository delivered through `orq run`, with the real codex RED, the real claude GREEN, the real `shipcraft pr` and `gh`, ended by the owner's merge click (or the orchestrating session's, where the owner allowed it; orq never merges). The PR of that item records the progress lines, the duration of `shipcraft pr`, the title and body GitHub shows, which stream carried any Shipcraft refusal and whether anything follows it on that stream (fact 7: the adapter takes everything from the refusal's first line to the end), and whether `--title` and `--body` behave as choices 2 and 3 expect.
- Read-only live checks of the gh adapter, by hand, recorded in this item's PR: `pull_request` on `item/008-ctrl-c` and `pull_request_number(13)` against the real `gh` (MERGED, merge commit 042d9f7), `pull_request_number(5)` (OPEN), `pull_request` on a branch with no PR (`None`), and `statuses` at 68d2538 and d3ac435. No write command is run.
- `shipcraft pr`'s output is captured, not streamed: for up to about 50 minutes (1800 s CI and 1200 s review) orq prints nothing after `orq: shipcraft pr started:`. A later item may stream Shipcraft's lines.
- A SIGTERM or SIGHUP sent to orq alone while `shipcraft pr` runs leaves it running (choice 4): it may still push, run CI and the Codex review (an orphaned agent session, up to 1200 s), publish both statuses and post its review comment after orq exits. It never merges and adds no commit. The refusal's Next line says to check whether it still runs. Stopping it, as item 008 announced for this item, is left to a later item.
- A signal during `shipcraft pr` leaves the body's temporary folder in the temporary folder: the watcher exits at once, and orq does not remove it, since `shipcraft pr` may still read it (choice 3).
- A terminal Ctrl-C during `shipcraft pr` also kills `shipcraft pr`; the core's own refusal races the interrupted one, and item 008's gate writes exactly one (item 008's Limits).
- A terminal Ctrl-C during a read of the wait also stops `gh`, which runs in orq's group. One `orq: gh pr view failed: …; reading again in 30 s` line may reach stdout before the watcher's refusal. The exit code and stderr are the watcher's.
- The watcher learns the stage from progress lines, as in item 008. A later entry point (the board, the MCP server) may need a structured progress event instead.
- 0.1 reads both statuses and so needs `[execution] ci` and `review` set to `local`, as this repository has. A project with a layer `off` or on `github` is refused after `shipcraft pr` exits 0 with "no shipcraft/<layer> result", although Shipcraft calls the PR ready (fact 14); a later item reads Shipcraft's verdict for such layers. For `github`, whether `shipcraft/ci` is final when `shipcraft pr` exits was not measured.
- main has no branch protection and no ruleset (fact 13), so GitHub's button checks no status; `shipcraft merge` does. orq's lines name `shipcraft merge <n>` first (choice 9).
- A PR the owner merges between `shipcraft pr`'s exit and orq's first read is refused as merged, not open (step 5), although its facts may be green. The item is done on GitHub; only orq's exit code is wrong. It needs a merge within seconds, so 0.1 accepts it.
- The rounds item adds a new function and a new ports struct, as this item did beside `run_green`; `run_pr`, `PrPorts` and `Hosting` stay frozen. It will need a structured outcome (state fix, the round, the head, the PR's number), not a refusal's text, and the review notes or the CI log (spec-01), which `CommitStatus` does not carry: they come through a new trait. The time of day, if a later behavior needs it, comes through a new trait beside `Clock` (sleep only here).
- orq reads only the commit statuses `shipcraft/ci` and `shipcraft/review`. GitHub Actions check runs (`lint`, `test`, `pr-title`) are not statuses and are not read: "review approved" does not mean the Actions passed. The owner sees them before the merge.
- A Shipcraft CI failure was never captured in this repository (fact 5); its description in criterion 2 is made from fact 8's strings, and no fixture holds one.
- The first status of each context in the API's list is taken. The combined endpoint gives the latest status per context; a status posted by another app under the same context would be read the same way.
- `gh pr view <branch>` picks the PR GitHub links to that branch. A branch with an old closed PR and a new open one was not tried; the run creates a new branch each time, so it does not happen in 0.1.
- `{owner}/{repo}` needs a GitHub remote that gh can choose without a prompt. With several remotes and no default, gh fails (prompts are disabled) and orq refuses with gh's last line.
- `gh` missing is found only after `shipcraft pr` ran (which itself uses gh). `dry_run` does not check it; `orq doctor` will.
- A fix round, a review round and a cap are not run by orq: every failure stops the run in state fix, below both caps. The roadmap's "Reactions to PR, CI and review with a round cap" adds them.
- The wait has no limit and no "PR with no activity" timer; Ctrl-C or a closed terminal ends it, and the PR stays open.
- A new head during the wait stops the run, even when the pusher was the owner fixing a typo. The owner runs `shipcraft pr` again and merges.
- The title holds the item's title as written, with its version marker (for example `(0.1 Pilot)`), and the type is always `feat`. The owner can edit it before the merge.
- No resume: a run refused after `shipcraft pr` leaves the branch pushed and the PR open. The Next lines say what to do by hand.
- From item 008's live check: the headless claude session starts every MCP server configured on the machine. A later item may pass `--strict-mcp-config`.
- Item 007's and 008's limits on `GIT_*` in agent sessions, codex helpers outside the session's group, the base fixed to `main`, and the tests' use of the system git config still hold.

### Samples the fakes replay

Each fixture goes only where a test reads it (every fixture folder is inside `test_globs`, so each is locked):

- `crates/orq-adapter-github/tests/fixtures/`: `pr-view-13-merged.json`, `pr-view-5-open.json`, `pr-view-13-closed-made.json`, `pr-none-stderr.txt`, `status-68d2538-success.json`, `status-d3ac435-review-failure.json`, `status-7b25e30-pending.json`, and the helper `run_support.rs` (see the test rules).
- `crates/orq-adapter-shipcraft/tests/fixtures/`: `shipcraft-pr-refusal.txt`.
- `crates/orq-cli/tests/fixtures/`: `pr-view-13-merged.json`, `pr-view-13-open-made.json`, `pr-view-13-closed-made.json`, `status-68d2538-success.json`, `status-d3ac435-review-failure.json`, `shipcraft-pr-approve.txt`, `shipcraft-pr-changes-requested.txt`.

What each holds:

- Live (facts 1 and 2): `pr-view-13-merged.json` and `pr-view-5-open.json`, the exact stdout of `gh pr view 13` and `gh pr view 5`.
- Live (fact 3): `pr-none-stderr.txt`, the exact stderr for `nonexistent-branch-xyz`.
- Live (facts 4 and 5), each the captured one-line JSON with its `repository` member removed (unused, and most of the bytes), every other member and its order as captured, and a newline at the end: `status-68d2538-success.json`, `status-d3ac435-review-failure.json` (Blocking 1) and `status-7b25e30-pending.json` (no statuses). Their exact text, so the RED needs no network:

    ```json
    {"state":"success","statuses":[{"url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/statuses/68d2538787714139583150e290eeaac5d4742506","avatar_url":"https://avatars.githubusercontent.com/oa/1157143?v=4","id":60774946697,"node_id":"SC_kwDOWIRous8AAAAOJngXiQ","state":"success","description":"on this machine: CI passed","target_url":null,"context":"shipcraft/ci","created_at":"2026-12-06T04:15:30Z","updated_at":"2026-12-06T04:15:30Z"},{"url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/statuses/68d2538787714139583150e290eeaac5d4742506","avatar_url":"https://avatars.githubusercontent.com/oa/1157143?v=4","id":60775051778,"node_id":"SC_kwDOWIRous8AAAAOJnmyAg","state":"success","description":"on this machine: APPROVE, Blocking 0 (codex)","target_url":null,"context":"shipcraft/review","created_at":"2026-12-06T04:19:24Z","updated_at":"2026-12-06T04:19:24Z"}],"sha":"68d2538787714139583150e290eeaac5d4742506","total_count":2,"commit_url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/68d2538787714139583150e290eeaac5d4742506","url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/68d2538787714139583150e290eeaac5d4742506/status"}
    ```

    ```json
    {"state":"failure","statuses":[{"url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/statuses/d3ac435cd63faaaccdb3a882b31492ddcb140be8","avatar_url":"https://avatars.githubusercontent.com/oa/1157143?v=4","id":60774134721,"node_id":"SC_kwDOWIRous8AAAAOJmuzwQ","state":"success","description":"on this machine: CI passed","target_url":null,"context":"shipcraft/ci","created_at":"2026-12-06T03:45:12Z","updated_at":"2026-12-06T03:45:12Z"},{"url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/statuses/d3ac435cd63faaaccdb3a882b31492ddcb140be8","avatar_url":"https://avatars.githubusercontent.com/oa/1157143?v=4","id":60774224516,"node_id":"SC_kwDOWIRous8AAAAOJm0ShA","state":"failure","description":"on this machine: CHANGES REQUESTED, Blocking 1 (codex)","target_url":null,"context":"shipcraft/review","created_at":"2026-12-06T03:48:40Z","updated_at":"2026-12-06T03:48:40Z"}],"sha":"d3ac435cd63faaaccdb3a882b31492ddcb140be8","total_count":2,"commit_url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/d3ac435cd63faaaccdb3a882b31492ddcb140be8","url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/d3ac435cd63faaaccdb3a882b31492ddcb140be8/status"}
    ```

    ```json
    {"state":"pending","statuses":[],"sha":"7b25e307541f882ac5114f151b0209a65752369d","total_count":0,"commit_url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/7b25e307541f882ac5114f151b0209a65752369d","url":"https://api.github.com/repos/victorassisalves/shipcraft-orchestrator/commits/7b25e307541f882ac5114f151b0209a65752369d/status"}
    ```
- Made for this item, tagged in the fixture's name: `pr-view-13-open-made.json` (fact 1's line with `"mergeCommit":null` and `"state":"OPEN"`, the shape of fact 2), `pr-view-13-closed-made.json` (the same with `"state":"CLOSED"`). No CI failure fixture is made: the core cases are in memory, and no adapter or binary case reads one.
- Live, item 004 (fact 7): `shipcraft-pr-approve.txt` and `shipcraft-pr-changes-requested.txt` without their last two lines (the `exit 0` or `exit 1` line added by hand and the empty line after it), so each fixture ends with the newline after Shipcraft's last line (`… merge with `shipcraft merge 7`.` and `Next: fix what the layer reported, commit and run shipcraft pr again`). The fakes print the approval on stdout; for changes requested, every line but the last three on stdout and the three refusal lines on stderr (the split is assumed, fact 7). `shipcraft-pr-refusal.txt` holds those three lines alone.
- The fake `gh` of the binary's cases writes the case's own HEAD over the captured head id (`68d2538787714139583150e290eeaac5d4742506`, and `d3ac435cd63faaaccdb3a882b31492ddcb140be8` in the review failure) with `/usr/bin/sed`, so the PR head and the status's `sha` are the local HEAD. Every other byte is replayed.
- Reused unchanged: item 007's fixtures of `crates/orq-cli/tests/fixtures/` (`lock-open.json`, `lock-closed.json`, `status.txt`, `status-open-lock.txt`, `red-stdout.txt`, `red-stderr.txt`, `codex-red-events.jsonl`, `codex-red-last-message.txt`, `claude-green-result.json`, `brief-red.md`, `brief-green.md`, `item-002-rounds-and-sha.md`, `shipcraft.toml`).

## Frozen interface

Additions only. Everything items 001 to 008 froze stays as it is, `run_red`, `run_green`, `RunPorts`, `GreenPorts` and `interrupted_refusal` included.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::time::Duration;

impl Sha {
    /// The id as lowercase hex digits, 40 or 64 of them.
    pub fn as_str(&self) -> &str;
}

/// Port: `shipcraft pr`. Never gains a required method.
pub trait ShipcraftPr {
    /// Runs `shipcraft pr --title <title> --body <file>` in the project, `body` written to a
    /// file outside it. `Ok` on exit 0; a Shipcraft refusal is `Refused`.
    fn pr(&self, title: &str, body: &str) -> Result<(), ToolError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrState { Open, Closed, Merged }

/// A pull request as the hosting reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequest { /* private fields */ }
impl PullRequest {
    pub fn new(number: u64, state: PrState, head: Sha, merge_commit: Option<Sha>, url: &str) -> PullRequest;
    pub fn number(&self) -> u64;
    pub fn state(&self) -> PrState;
    pub fn head(&self) -> Sha;
    pub fn merge_commit(&self) -> Option<Sha>;
    pub fn url(&self) -> &str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatusState { Success, Failure, Error, Pending }

/// One commit status: its context, its own state and its description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitStatus { /* private fields */ }
impl CommitStatus {
    pub fn new(context: &str, state: StatusState, description: &str) -> CommitStatus;
    pub fn context(&self) -> &str;
    pub fn state(&self) -> StatusState;
    pub fn description(&self) -> &str;
}

/// Port: what orq reads of the hosting. Never gains a required method. Never writes.
pub trait Hosting {
    /// The PR whose head branch is `branch`; `Ok(None)` when there is none.
    fn pull_request(&self, branch: &str) -> Result<Option<PullRequest>, ToolError>;
    /// The PR with this number; a PR that does not exist is an error.
    fn pull_request_number(&self, number: u64) -> Result<PullRequest, ToolError>;
    /// The latest status of each context on `commit`, in the hosting's order.
    fn statuses(&self, commit: &Sha) -> Result<Vec<CommitStatus>, ToolError>;
}

/// Port: time. Never gains a required method.
pub trait Clock {
    fn sleep(&self, duration: Duration);
}

/// The ports `run_pr` uses: `run_green`'s ports and the three above. Never grows.
pub struct PrPorts<'a> { /* private fields */ }
impl<'a> PrPorts<'a> {
    pub fn new(
        green: &'a GreenPorts<'a>,
        pr: &'a dyn ShipcraftPr,
        hosting: &'a dyn Hosting,
        clock: &'a dyn Clock,
    ) -> PrPorts<'a>;
}

/// Where `run_pr` stopped: state done, after the merge commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrRun { /* private fields */ }
impl PrRun {
    pub fn item(&self) -> &ItemSpec;
    /// "item/<id>-<slug>".
    pub fn branch(&self) -> &str;
    /// The RED's lock, closed.
    pub fn lock(&self) -> &str;
    pub fn number(&self) -> u64;
    pub fn url(&self) -> &str;
    /// The PR head CI and review judged: the commit whose lock closed.
    pub fn head(&self) -> Sha;
    pub fn merge_commit(&self) -> Sha;
}

/// `orq run` without `--dry-run`: the RED, the GREEN, `shipcraft pr`, the facts and the
/// merge wait, in the order under Behavior. `timeout` applies to each session; `poll` is
/// the sleep between two reads of the wait. `progress` gets each line, without a newline.
pub fn run_pr(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &PrPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<PrRun, Refusal>;

/// The refusal `orq run` writes when SIGINT, SIGTERM or SIGHUP interrupts it after
/// `shipcraft pr` started (item 009 choice 13). `pr` is the PR's number and url once read.
/// Pure: reads nothing.
pub fn interrupted_pr_refusal(signal: &str, branch: &str, pr: Option<(u64, &str)>) -> Refusal;
```

Crate `orq-adapter-github` (new; depends on `orq-core` and `serde_json = "1"`):

```rust
pub struct GhCli { /* private fields */ }
impl GhCli {
    /// `gh` from PATH, run in `project`; a missing one is `Missing { program: "gh" }`.
    pub fn new(project: &Path) -> GhCli;
    /// Runs that program; a missing one is `Missing { program: <that path> }`.
    pub fn with_program(project: &Path, program: &Path) -> GhCli;
    /// The children's base environment is exactly these variables, minus every `GIT_*` one,
    /// plus `GIT_CEILING_DIRECTORIES` and `GH_PROMPT_DISABLED=1`.
    pub fn with_environment(self, vars: &[(&str, &str)]) -> GhCli;
}
impl orq_core::Hosting for GhCli {}
```

Crate `orq-adapter-shipcraft` (no new dependency):

```rust
impl orq_core::ShipcraftPr for ShipcraftCli {}
```

`architecture/blueprint.toml`: the adapters layer's `crates` gains `"orq-adapter-github"`. No other blueprint change; no new external package (`serde_json` is already in `Cargo.lock`). The PR names ADR-003, ADR-004 and ADR-009.

`orq-cli`'s interface does not change: `orq run <project> <item> [--dry-run]` and `orq --version`, the usage line, and the exit codes of spec-04, with the output under Behavior.

The RED's stubs: `run_pr` returns `Err(Refusal::new("orq", "stub", "stub", "stub"))`; `interrupted_pr_refusal` returns that same stub refusal; `Sha::as_str` returns `""`; the accessors return what their constructors got; `GhCli`'s three methods and `ShipcraftCli::pr` return `Err(ToolError::Failed { what: "stub".into(), detail: "stub".into() })` and run nothing. `orq-cli` keeps calling `run_green` until the GREEN.

Tests live in new files: `crates/orq-core/tests/run_pr.rs` (in-memory fakes, no process), `crates/orq-adapter-github/tests/gh_cli.rs` and `crates/orq-adapter-shipcraft/tests/shipcraft_pr.rs` (fake programs given by path), and `crates/orq-cli/tests/run_pr.rs` (the `orq` binary with a real temporary repository and fakes). The one locked file this item changes is `crates/orq-cli/tests/run_green.rs`, for criterion 22 only. Fixtures go under each crate's `tests/fixtures/`, inside `test_globs`. No test runs a real codex, claude, Shipcraft or gh, or reaches the network or GitHub.

How the temporary repositories and the fakes are built: exactly item 006's section of that name with item 007's and item 008's additions, plus these. A case that breaks it is a wrong test, whatever it asserts.

- The new process test files reuse the locked helpers unchanged: `crates/orq-cli/tests/fixtures/run_support.rs` (as `run_green.rs` does) and `crates/orq-adapter-shipcraft/tests/fixtures/run_support.rs`. `crates/orq-adapter-github/tests/` gets its own helper, `crates/orq-adapter-github/tests/fixtures/run_support.rs`, a copy of `crates/orq-adapter-shipcraft/tests/fixtures/run_support.rs` (one helper for git, `clean_command` for every process, `script` with its `pwd -P` check). Every `git` goes through `git_at`, every process through `clean_command`, every fake through `script`.
- No real `gh` can run. In `crates/orq-adapter-github/tests/gh_cli.rs` the child's `PATH` is exactly `<case root>/bin`. In `crates/orq-cli/tests/run_pr.rs` the child's `PATH` is exactly `<case root>/bin:<case root>/tools`, never `child_path()`, so a `gh` in `/usr/bin` (fact 10) is never found; the fakes call every program but `git` and the shell's builtins (`printf`, `[`, `pwd`, `exec`, `exit`) by absolute path (`/bin/cat`, `/bin/cp`, `/bin/mkdir`, `/bin/sleep`, `/usr/bin/cmp`, `/usr/bin/sed`, `/usr/bin/wc`), and `git` stays bare and is found through `tools`, which holds only `git`. `/bin` is not added: on Ubuntu runners it is `/usr/bin`, where gh lives (fact 10). So the fakes of this file are copies of item 006's and 007's with `mkdir -p` written `/bin/mkdir -p`: in the codex RED (`mkdir -p 'crates/demo/tests'`), the shipcraft `red` branch (`mkdir -p '.shipcraft/locks'`) and the claude GREEN's file (`mkdir -p 'crates/demo/src'`), the only bare programs in `run_green.rs`'s fakes. Every case of that file installs the fake `gh`. The adapter cases give `GhCli` the fake by `with_program` and never use `GhCli::new`. The child (`orq` or a fake run by an adapter) has `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN`, `GITHUB_ENTERPRISE_TOKEN`, `GH_HOST`, `GH_REPO` and `GH_CONFIG_DIR` removed, except where criterion 15 sets a made-up `GH_TOKEN` to check that it passes through, and except the fake shipcraft of criteria 16 and 17: `ShipcraftCli` has no `with_environment` and starts it with the test process's environment, as in the locked `shipcraft_cli.rs` and `shipcraft_phase.rs`. That fake runs no git and no gh, and records nothing of its environment.
- `orq` runs with `TMPDIR` set to `<case root>/tmp`, a folder the test creates, so the body file and codex's `-o` folder land inside the case. After `orq` exits on its own (exit 0 or 1), `<case root>/tmp` holds no entry. After a signal it is not checked: the body folder stays (choice 3), and the test removes it with the case folder. The shipcraft adapter's cases run in process and cannot set `TMPDIR` (`set_var` is unsafe, and `unsafe_code` is forbidden): the adapter writes the body under the test process's temporary folder, outside `CARGO_TARGET_TMPDIR`, and criteria 16 and 17 check that it is outside the project and removed. Codex's `-o` folder in `run_green.rs` is the precedent.
- The fake `gh` of the binary's cases first checks `pwd -P` (through `script`) and that `git rev-parse --show-toplevel` prints the canonical project, and exits 97 without output when either differs. It appends its arguments to `gh.calls`, one per line. For `pr view <x> --json number,state,headRefOid,mergeCommit,url`, it appends `view` to `gh.views` and prints the case's view sample number k (k = the lines of `gh.views`), with the captured head id replaced by `git rev-parse HEAD`. For `api repos/{owner}/{repo}/commits/<sha>/status?per_page=100`, it exits 97 unless `<sha>` is `git rev-parse HEAD`, and prints the case's status sample with the captured id replaced. For k beyond the case's view samples, it records and exits 97 with no output. Anything else (`pr merge` included) records and exits 97.
- The fake `shipcraft` of the binary's cases is item 007's (`status`, `red`) plus `pr`: it records its arguments, exits 97 unless the argument after `--body` names a file that exists and is not inside the project, copies that file to `<case root>/pr-body.txt`, prints the case's `shipcraft pr` sample, and exits 0 or 1 as the criterion says. It reads nothing from standard input.
- The fake `claude` GREEN is item 007 criterion 13's (it commits `feat: GREEN by the fake claude` and the close commit). The fake `codex` RED is item 006's.
- A fake recording `gh` in the adapter's cases prints its own environment (`/usr/bin/env`) to `gh.env` when criterion 15 asks for it, and reads nothing from standard input. Standard input `/dev/null` is a code-review point, not a test: nextest gives every test a `/dev/null` stdin (`scripts/test-junit.sh`), so no test could tell.
- A guard copied from item 008's `run_interrupt.rs` never adds `gh.ready`'s pid to its kill list: that pid is only waited on until `kill -0` fails. The guard kills only orq's own group (`-<orq pid>`), so a reused pid can never take an unrelated group down.

## Acceptance criteria (countable)

In `orq-core` (`crates/orq-core/tests/run_pr.rs`), with in-memory fakes of the eleven ports (`GreenPorts`'s eight, `ShipcraftPr`, `Hosting`, `Clock`) that record every call in order, item 007's defaults for the RED and GREEN part (row (a): `head` returns `R` = forty `a`s, then `H` = forty `b`s, then `H`), a 3 s timeout and a poll of 30 s. Unless a criterion says otherwise: `pr` returns `Ok(())`; `pull_request` returns PR `13`, OPEN, head `H`, no merge commit, url `U` = `https://github.com/victorassisalves/shipcraft-orchestrator/pull/13`; `statuses` returns `shipcraft/ci` success `on this machine: CI passed` and `shipcraft/review` success `on this machine: APPROVE, Blocking 0 (codex)`; `pull_request_number` returns PR 13 OPEN at `H`, then PR 13 MERGED at `H` with merge commit `M` = `042d9f72856b2055767864d16ee947dea750d7c3`. `C` is the Shipcraft refusal of fact 7 (three lines). `N` is forty `c`s. "Choice 11's Next" is `Next: check gh pr view item/002-rounds-and-sha (shipcraft pr may have pushed the branch and opened its PR), fix what failed, then run shipcraft pr on item/002-rounds-and-sha again and merge the PR yourself`. "The waiting line" is `orq: waiting for your merge of PR #13 (shipcraft merge 13, or the button on U); orq never merges`, with `U` written out.

1. The approved path. `run_pr(.., "main", 3 s, 30 s, ..)` returns `PrRun` with branch `item/002-rounds-and-sha`, the lock, number 13, url `U`, head `H` and merge commit `M`. Progress is exactly item 007's ten lines up to `orq: green committed: lock .shipcraft/locks/66a3beb6a1da.json closed`, then `orq: shipcraft pr started: feat: item 002, A title`, `orq: shipcraft pr ended: exit 0`, `orq: pr #13 U at H`, `orq: ci passed at H: on this machine: CI passed`, `orq: review approved at H: on this machine: APPROVE, Blocking 0 (codex)`, the waiting line, `orq: merged M`, `orq: done: item 002` (with `U`, `H` and `M` written out). No `stopped at pr` line. `pr` was called once with the title `feat: item 002, A title` and the body `Item 002: A title\n\nItem file: docs/items/item-002-rounds-and-sha.md\nOpened by orq run on item/002-rounds-and-sha. orq never merges; the owner does (ADR-009).\n`, after the third `status` and the third `head`. Then, in order: `pull_request("item/002-rounds-and-sha")` once, `statuses(H)` once, `pull_request_number(13)`, `sleep(30 s)`, `pull_request_number(13)`. `sleep` was called exactly once. Two more sub-cases, each `Ok` with the same calls: `shipcraft/review` success with the description `on this machine: verdict from codex reused (same file versions)` (no `Blocking N`, fact 8) gives the progress line `orq: review approved at H: on this machine: verdict from codex reused (same file versions)`, so approval never depends on the description; `shipcraft/ci` success with the description `a\nb\u{1b}` gives the progress line `orq: ci passed at H: ab` (choice 17).
2. CI did not pass. Three sub-cases, each with `shipcraft/ci` not passing. Failure `on this machine: shipcraft ci failed (exit code 1)` after `Ok`, and the same after `pr` returns `Refused(C)`: the refusal is exactly `orq refused: shipcraft/ci did not pass on PR #13`, `Why: shipcraft/ci is failure at H: on this machine: shipcraft ci failed (exit code 1)`, `Next: read .git/shipcraft/output/ci.log (Shipcraft's CI log), fix the failure on item/002-rounds-and-sha as AGENTS.md says (a behavior fix takes a new RED and GREEN), then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13; orq run does not run fix rounds yet`. Error `on this machine: CI refused (shipcraft pr output says why)` after `Ok`: the refusal is exactly `orq refused: shipcraft/ci ended in error on PR #13`, `Why: shipcraft/ci is error at H: on this machine: CI refused (shipcraft pr output says why)`, `Next: read .git/shipcraft/output/ci.log, fix what made CI refuse, then run shipcraft pr on item/002-rounds-and-sha again and merge it yourself with shipcraft merge 13; orq run does not run fix rounds yet`. Progress ends with `orq: pr #13 U at H` after `Ok`, and with `orq: pr #13 U at H`, `orq: shipcraft pr refused:`, `orq: > shipcraft refused: PR #8 is not ready: review requested changes`, `orq: > Why: merging requires green CI and review on the latest PR commit`, `orq: > Next: fix what the layer reported, commit and run shipcraft pr again` after `Refused(C)` (and `orq: shipcraft pr ended: refused` before the `pr #13` line). No `pull_request_number` and no `sleep`.
3. The review did not approve. Two sub-cases: `pr` returns `Refused(C)` and `shipcraft/review` is failure `on this machine: CHANGES REQUESTED, Blocking 1 (codex)` (the measured common path); `pr` returns `Ok` and `shipcraft/review` is error `on this machine: review error (timeout)`. In the first, the refusal is exactly `orq refused: shipcraft/review did not approve PR #13`, `Why: shipcraft/review is failure at H: on this machine: CHANGES REQUESTED, Blocking 1 (codex)`, `Next: read the review on U and start a review round on item/002-rounds-and-sha as AGENTS.md says (only Blocking findings open one: a new RED, then a GREEN), then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13; orq run does not run review rounds yet`. In the second, it is exactly `orq refused: shipcraft/review ended in error on PR #13`, `Why: shipcraft/review is error at H: on this machine: review error (timeout)`, `Next: run shipcraft pr on item/002-rounds-and-sha again (Shipcraft runs the review again); if it errors again, change the reviewer or the timeout as Shipcraft says, then merge it yourself with shipcraft merge 13; orq run does not run review rounds yet`. Progress holds `orq: ci passed at H: on this machine: CI passed`, then, in the first sub-case only, the four quote lines of criterion 2. No `pull_request_number` and no `sleep`.
4. No result, or Shipcraft says no alone. After `Ok`: `statuses` returning `[]` gives `orq refused: no shipcraft/ci result on PR #13 at H`, `Why: shipcraft pr exited 0, but shipcraft/ci is missing at H (orq 0.1 needs that layer to run on this machine)`, choice 11's Next; `shipcraft/ci` pending gives the same with `pending`; `shipcraft/ci` success and `shipcraft/review` pending gives `orq refused: no shipcraft/review result on PR #13 at H` with `Why: shipcraft pr exited 0, but shipcraft/review is pending at H (orq 0.1 needs that layer to run on this machine)`. After `Refused(C)`: `shipcraft/ci` pending, and both successes, each give `C` unchanged (`Refusal::text` equal to its three lines), with no quote line in progress. No `pull_request_number` in any sub-case but the last: after `Ok`, `statuses` = [`shipcraft/ci` success, `shipcraft/ci` failure, `shipcraft/review` success] reaches the wait and ends `Ok` (the first `shipcraft/ci` is taken).
5. `shipcraft pr` did not end in a result. `Err(Missing { program: "shipcraft" })` gives `orq refused: shipcraft is not installed or not on PATH`, `Why: orq run starts shipcraft and could not find it`, choice 11's Next; `Err(Failed { what: "shipcraft pr", detail: "exit 97" })` gives `orq refused: shipcraft pr failed`, `Why: exit 97`, choice 11's Next. In both, progress ends with `orq: shipcraft pr started: feat: item 002, A title` and no `Hosting` method was called. `Refused(C)` with `pull_request` `Ok(None)` gives `C` unchanged; `Ok(())` with `Ok(None)` gives `orq refused: no PR for item/002-rounds-and-sha after shipcraft pr`, `Why: shipcraft pr exited 0, and gh pr view item/002-rounds-and-sha found no PR`, choice 11's Next. Neither calls `statuses`.
6. The PR facts before the statuses, each with no `statuses` call and no `sleep`: `pull_request` at head `N` gives `orq refused: PR #13 head N is not HEAD H of item/002-rounds-and-sha`, `Why: orq reads CI and review only for the commit whose lock closed`, choice 11's Next, and no `pr #13` line; PR 13 CLOSED gives `orq refused: PR #13 for item/002-rounds-and-sha is closed, not open`, and MERGED gives `… is merged, not open`, each with `Why: orq waits for the merge only on an open PR whose CI and review it read`; `pull_request` returning `Failed { what: "gh pr view", detail: "exit 1: boom" }` gives `orq refused: gh pr view failed`, `Why: exit 1: boom`, choice 11's Next; the third `head` returning `"zz"` gives exactly `orq refused: HEAD of item/002-rounds-and-sha is not a commit id: zz`, `Why: orq reads CI and review only for a full commit id`, `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha`, and `pr` is never called. With `pr` returning `Refused(C)`, `pull_request`'s `Failed` gives the same `gh pr view failed` refusal, and progress ends with `orq: shipcraft pr ended: refused`, `orq: shipcraft pr refused:` and the three `orq: > ` lines of criterion 2; the head mismatch after `Refused(C)` likewise ends progress with those four lines and no `pr #13` line.
7. How the wait ends, each with `pull_request_number` answering as the sub-case says, after the waiting line:
    - First read CLOSED: `orq refused: PR #13 was closed without a merge`, `Why: gh pr view 13 says CLOSED and gives no merge commit`, `Next: reopen it at U and merge it yourself with shipcraft merge 13, or start the item over as AGENTS.md says; orq run does not resume`; no `sleep`.
    - First read OPEN at `N`: `orq refused: PR #13 has a new head N while orq waited`, `Why: shipcraft/ci and shipcraft/review were read at H, and nothing has judged N yet`, `Next: run shipcraft pr on item/002-rounds-and-sha to judge N, then merge it yourself with shipcraft merge 13`; no `sleep`.
    - First read MERGED at `N` with `M`: `orq refused: PR #13 was merged at N, not at H`, `Why: orq read shipcraft/ci and shipcraft/review at H only`, `Next: check the statuses of N on U and main after the merge commit M`; no `sleep`.
    - Reads OPEN at `H`, MERGED at `H` with no merge commit, MERGED at `H` with `M`: `Ok`, `sleep(30 s)` called exactly twice, progress ending `orq: merged M`, `orq: done: item 002`.
8. Failed reads in the wait. Four reads returning `Failed { what: "gh pr view", detail: "exit 1: offline" }`, then MERGED at `H` with `M`: `Ok`; progress holds four lines `orq: gh pr view failed: exit 1: offline; reading again in 30 s` between the waiting line and `orq: merged M`; `sleep` called four times. Five failed reads: `orq refused: gh pr view failed 5 times in a row while orq waited`, `Why: exit 1: offline`, `Next: PR #13 stays open at U; merge it yourself with shipcraft merge 13 once you checked it; orq run does not resume`, after four `sleep` calls and four retry lines. Failed, OPEN at `H`, then four Failed, then MERGED: `Ok` (the OPEN read sets the count to 0). `Err(Missing { program: "gh" })` on the first read: `orq refused: gh is not installed or not on PATH`, `Why: orq run starts gh and could not find it`, and the wait's Next line; no `sleep`.
9. `run_pr` keeps item 006's and 007's refusals. For each sub-case, `run_pr` and `run_green`, given fakes built the same way, return equal `Refusal`s, `run_pr`'s progress equals `run_green`'s, and `pr`, the three `Hosting` methods and `sleep` were never called: the mechanical lane (item 006 step 2); no GREEN brief (item 007 criterion 3); the GREEN changed nothing (item 007 criterion 5, the timeout sub-case); the lock still open after the green commit in row (a) (item 007 criterion 8); a commit after the close commit (item 007 criterion 8, the last sub-case).
10. `interrupted_pr_refusal("SIGINT", "item/002-rounds-and-sha", Some((13, U))).to_string()` is exactly `orq refused: orq run was interrupted`, `Why: orq got SIGINT after shipcraft pr opened PR #13`, `Next: PR #13 stays open at U; merge it yourself with shipcraft merge 13 once shipcraft/ci and shipcraft/review pass at its head, or start a review round as AGENTS.md says; orq never merges`, joined by `\n`. With `("SIGTERM", "item/002-rounds-and-sha", None)`: `orq refused: orq run was interrupted`, `Why: orq got SIGTERM while shipcraft pr ran on item/002-rounds-and-sha`, `Next: check whether shipcraft pr still runs and gh pr view item/002-rounds-and-sha, then run shipcraft pr on item/002-rounds-and-sha again and merge the PR yourself`.
11. `Sha::as_str`: `Sha::parse` of forty hex digits in upper case gives `as_str` equal to the same digits in lower case; sixty-four digits give sixty-four; `Sha::parse(s.as_str())` equals `s`.

In `orq-adapter-github` (`crates/orq-adapter-github/tests/gh_cli.rs`), with a recording fake `gh` given by `with_program`, run in a project folder of the case (a real repository is not needed: the fake does not run git), and `with_environment` holding only `PATH=<case root>/bin`, `HOME` and `XDG_CONFIG_HOME` set to the case's empty folder: The fake runs no git and calls every program but the shell's builtins by absolute path (`/bin/cat`, `/usr/bin/env`), so no `gh` other than the fake is on its PATH.

12. Reading a PR. The fake prints `pr-view-13-merged.json` and exits 0: `pull_request("item/008-ctrl-c")` gives `Some` PR 13, MERGED, head 68d2538…, merge commit 042d9f7… (full ids), url `U`; the recorded arguments are exactly `pr`, `view`, `item/008-ctrl-c`, `--json`, `number,state,headRefOid,mergeCommit,url`, and the fake ran in the canonical project (`pwd -P`). `pull_request_number(5)` with `pr-view-5-open.json` gives PR 5, OPEN, head fb011fe…, no merge commit, with arguments `pr`, `view`, `5`, `--json`, `number,state,headRefOid,mergeCommit,url`. `pr-view-13-closed-made.json` gives CLOSED. The fake printing `pr-none-stderr.txt` on stderr and exiting 1 gives `Ok(None)` from `pull_request`, and `Failed { what: "gh pr view", .. }` from `pull_request_number(99)`.
13. Unreadable PRs, each `Failed { what: "gh pr view", .. }`: exit 1 with stderr `HTTP 502: boom` (the detail holds `exit 1` and `HTTP 502: boom`); exit 4 with nothing on stdout or stderr (detail exactly `exit 4`); stdout `not json`; `headRefOid` `"zz"`; `state` `"DRAFT"`; `mergeCommit` `{"oid":"zz"}`; `url` `"https://x/ y"`; `number` `0`. `pull_request("-x")` and `pull_request("")` are `Failed` and the fake was never run (no record). A program path that does not exist gives `Missing { program: <that path> }`.
14. Statuses. `statuses(68d2538…)` with `status-68d2538-success.json` gives exactly `shipcraft/ci` Success `on this machine: CI passed`, `shipcraft/review` Success `on this machine: APPROVE, Blocking 0 (codex)`; the arguments are exactly `api`, `repos/{owner}/{repo}/commits/68d2538787714139583150e290eeaac5d4742506/status?per_page=100`. `status-d3ac435-review-failure.json` gives review Failure `on this machine: CHANGES REQUESTED, Blocking 1 (codex)`. `status-7b25e30-pending.json` gives `[]`. `Failed { what: "gh api", .. }`: the success sample asked for another commit (its `sha` differs); a status whose `state` is `"weird"`; `statuses` not an array. A status whose description is null gives `""`; one whose description holds `a\u001b[2Kb\nc` gives `a[2Kbc`.
15. The environment and argv. With `with_environment` adding, to that `PATH=<case root>/bin`, `GIT_DIR=/nowhere`, `GIT_INDEX_FILE=/nowhere/i` and `GH_TOKEN=made-up-test-token`, the fake records its environment: no `GIT_*` variable but `GIT_CEILING_DIRECTORIES`, equal to the canonical parent of the project; `GH_PROMPT_DISABLED=1`; `GH_TOKEN=made-up-test-token` unchanged; and no recorded argument of `pull_request`, `pull_request_number` or `statuses` holds `made-up-test-token`. Across criteria 12 to 15, no recorded argument is `merge`, `create`, `edit`, `close`, `-X` or `--method`.

In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_pr.rs`), with a recording fake `shipcraft` given by `with_program`, a project folder of the case, and the process's `TMPDIR` left as it is (the fake checks the body's place):

16. The call. A fake that records its arguments, copies the file after `--body` to the case folder, records whether that path is absolute and outside the project, and exits 0: `pr("feat: item 002, it's \"quoted\"", "Item 002: x\n")` gives `Ok(())`. The arguments are exactly `pr`, `--title`, `feat: item 002, it's "quoted"`, `--body`, `<path>`, the path is absolute and outside the project, the copy's bytes are `Item 002: x\n`, the fake ran in the canonical project, and after `pr` returns the path does not exist.
17. The ends. Exit 1 with `shipcraft-pr-refusal.txt` on stderr after other lines on stdout gives `Refused` whose text is exactly those three lines; exit 1 with the refusal on stdout only gives the same `Refused`; exit 1 with only `boom` on stderr gives `Failed { what: "shipcraft pr", detail: "exit 1: boom" }`; exit 97 with nothing on stdout or stderr gives `Failed { what: "shipcraft pr", detail: "exit 97" }`; a program path that does not exist gives `Missing { program: <that path> }`. In each, the body's path recorded by the fake (when it ran) no longer exists afterwards.

The `orq` binary (`crates/orq-cli/tests/run_pr.rs`), each with a real temporary repository whose one commit holds the live `.shipcraft.toml` (`red` codex, `green` claude), item 002 at `docs/items/item-002-rounds-and-sha.md`, `brief-red.md` and `brief-green.md` at `.shipcraft/briefs/`, and a `.gitignore`; the fakes of the section above; `orq run <project> 002`. `G` is the case's HEAD after the run (`git rev-parse HEAD`), `U` and `M` as above, and the title line is `orq: shipcraft pr started: feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)`.

18. Approved and merged. `shipcraft pr` prints the approval sample and exits 0; the fake `gh` answers view 1 with `pr-view-13-open-made.json`, view 2 with `pr-view-13-merged.json`, and the status with `status-68d2538-success.json`. orq exits 0 with nothing on stderr. stdout is exactly item 007's ten lines of criterion 13 up to `orq: green committed: …`, then the title line, `orq: shipcraft pr ended: exit 0`, `orq: pr #13 U at G`, `orq: ci passed at G: on this machine: CI passed`, `orq: review approved at G: on this machine: APPROVE, Blocking 0 (codex)`, the waiting line, `orq: merged M`, `orq: done: item 002`. `gh.calls` is exactly `pr`, `view`, `item/002-rounds-and-sha`, `--json`, `number,state,headRefOid,mergeCommit,url`, `api`, `repos/{owner}/{repo}/commits/G/status?per_page=100`, `pr`, `view`, `13`, `--json`, `number,state,headRefOid,mergeCommit,url`. `shipcraft.calls` is `status`, `red`, `status`, `status`, `pr`, `--title`, `feat: item 002, CI and review rounds, tied to the commit SHA (0.1 Pilot)`, `--body`, then one path. `pr-body.txt` is exactly `Item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)\n\nItem file: docs/items/item-002-rounds-and-sha.md\nOpened by orq run on item/002-rounds-and-sha. orq never merges; the owner does (ADR-009).\n`. `item/002-rounds-and-sha` is checked out, `git rev-list --count main..HEAD` is 3, the tree is clean, and `<case root>/tmp` holds no entry.
19. Changes requested, the measured common path. `shipcraft pr` prints the changes-requested sample, its refusal on stderr, and exits 1; view 1 is `pr-view-13-open-made.json`; the status is `status-d3ac435-review-failure.json`. orq exits 1. stdout ends with the title line, `orq: shipcraft pr ended: refused`, `orq: pr #13 U at G`, `orq: ci passed at G: on this machine: CI passed`, `orq: shipcraft pr refused:` and the three `orq: > ` lines of criterion 2. stderr is exactly criterion 3's first sub-case's three lines with `G` for `H` and `U` written out. `gh.views` holds one line (no wait), and `gh.calls` has no line that is exactly `13` (a substring check would fail when the case's HEAD sha holds `13`).
20. Closed without a merge. As criterion 18, with view 2 answered by `pr-view-13-closed-made.json`. orq exits 1; stdout ends with the waiting line; stderr is exactly criterion 7's first sub-case's three lines. `gh.views` holds two lines.
21. Interrupted, two sub-cases, each sent to orq's pid only, with item 008's rules for ready records, `try_wait` before each signal, the 15 s deadline and the cleanup guard:
    - SIGINT in the wait: as criterion 18, but view 2 is `pr-view-13-open-made.json` too and the fake `gh`, after it printed view 2, writes `gh.ready` with its pid. Once `gh.ready` exists and that pid is gone, the test sends SIGINT. orq exits 130; stdout ends with the waiting line; stderr is exactly criterion 10's first three lines; `gh.views` holds two lines (orq was sleeping its 30 s).
    - SIGTERM during `shipcraft pr`: the fake `shipcraft`, for `pr`, writes `shipcraft.ready` and runs `exec /bin/sleep 300`. orq exits 143; stdout ends with the title line; stderr is exactly criterion 10's second three lines; `gh.calls` does not exist. Right after orq exits, the test runs `/bin/kill -s KILL -- -<orq pid>` (the sleeping fake stays in orq's group, choice 4). `<case root>/tmp` is not checked: the body folder stays, because the watcher exits while `shipcraft pr` still runs (choice 3); the test removes it with the case folder.
    - In the SIGINT sub-case, `gh.ready`'s pid is only waited on until `kill -0` fails; it is never added to the guard's kill list, which holds only orq's group (`-<orq pid>`).

In `crates/orq-cli/tests/run_green.rs` (locked by item 007), changed in place:

22. AC 13 and AC 14 keep their names, fakes and every assert of `closed` but these: `prepare` also installs a fake `gh` that records its call to `gh.calls` and exits 97; `expected` ends with the title line of criterion 18 instead of the `stopped at pr` and `next` lines; `closed` asserts exit 1 instead of 0, stderr of exactly three lines `orq refused: shipcraft pr failed`, `Why: exit 97` and choice 11's Next line, `shipcraft.calls` starting with `status`, `red`, `status`, `status`, `pr`, `--title`, the title, `--body`, and `gh.calls` not existing. AC 16 and AC 17 also get the fake `gh` through `prepare`; their asserts do not change. `invoke` is unchanged (no `TMPDIR`), so the body file goes to the runner's temporary folder and is removed by the adapter; that is accepted as for codex's `-o` folder in AC 14. Nothing else in the file changes.

Expected size: 23 test cases (21 new and 2 changed), under the limit of 40 and this item's cap of 36. Shipcraft counts cases, so the cap counts cases. By this budget (cases per criterion):

- `orq-core` (`run_pr.rs`): 1 for each of 1 to 11: 11.
- `orq-adapter-github` (`gh_cli.rs`): 1 for each of 12 to 15: 4.
- `orq-adapter-shipcraft` (`shipcraft_pr.rs`): 1 for each of 16 and 17: 2.
- The `orq` binary (`run_pr.rs`): 1 for each of 18 to 21: 4 new; 2 changed for 22 (`run_green.rs`).

A criterion's sub-cases go inside its cases, as in items 003 to 008. A packed case loops over its sub-cases with each assert labelled by its sub-case. Counted by distinct scenarios, these 23 cases hold 81: 43 in `orq-core` (3, 3, 2, 6, 4, 7, 4, 4, 5, 2 and 3 for criteria 1 to 11), 25 in the gh adapter (5, 11, 8 and 1 for criteria 12 to 15), 6 in the shipcraft adapter (1 and 5), and 7 in the binary (1, 1, 1 and 2 for criteria 18 to 21, and 2 for criterion 22). The PR says so once.

The RED may move a case between criteria but may not go past 36 cases in all, and it drops no criterion to fit. It changes no locked file but `crates/orq-cli/tests/run_green.rs`, and there only what criterion 22 says. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports.

## Review round 1 (PR #14, one Blocking finding)

Choice 3 says the body file is written "outside the project", because a file in the working tree makes the tree dirty and could be committed. But `ShipcraftCli` trusted `std::env::temp_dir()` without checking where it is. With `TMPDIR` pointing into the project, the body was written inside the working tree, and `shipcraft pr` ran on a dirty tree. The review's note adds a second gap: a relative `TMPDIR` was written relative to orq's current directory, but `shipcraft pr` runs in the project, so the path it got named no file there.

The rule is now:
- The body's base folder is `std::path::absolute(<temporary folder>)`, read against orq's current directory, as item 005 does for codex's `-o` folder, then canonicalized. The path given to `shipcraft pr` is that canonical base joined with the new folder and `pr-body.md`, so it is absolute.
- If the canonical base is the canonical project, or lies inside it (`Path::starts_with`, so whole components), `pr` returns `Failed { what: "shipcraft pr", detail: "the temporary folder <canonical base> is inside the project <canonical project>; set TMPDIR to a folder outside it" }`. It creates nothing and does not run `shipcraft`. This holds for a folder git ignores too: the rule is "outside the project", not "untracked".
- A base that cannot be made absolute or canonicalized gives the existing `cannot create a folder for the PR body under <base>: <error>` detail, and `shipcraft` does not run.
- The core is unchanged. A `Failed` from `shipcraft pr` is already refused as step 3 says: `orq refused: shipcraft pr failed`, `Why: <detail>`, choice 11's Next line.

Interface, additive (the rest stays frozen):

```rust
impl ShipcraftCli {
    /// The body's folder goes under `dir` instead of `std::env::temp_dir()`.
    /// The same rules apply: made absolute, canonicalized, refused inside the project.
    pub fn with_temp_dir(self, dir: &Path) -> ShipcraftCli;
}
```

`orq-cli` does not call it: orq keeps using `std::env::temp_dir()`. It exists so the adapter's in-process cases can name a temporary folder; they cannot set `TMPDIR`, because `set_var` is unsafe and `unsafe_code` is forbidden. The RED's stub returns `self` unchanged.

23. In `orq-adapter-shipcraft`, a new file `crates/orq-adapter-shipcraft/tests/shipcraft_pr_temp.rs` (`shipcraft_pr.rs` is locked), with criterion 16's recording fake given by `with_program`, the case's project folder, and `with_temp_dir`:
    - Refused, three sub-cases: `<project>/sub` (an existing empty folder); the project itself; and `<case>/link`, a symlink outside the project that points to `<project>/sub`. Each `pr("feat: x", "Item 002: x\n")` gives exactly `Failed { what: "shipcraft pr", detail: "the temporary folder <B> is inside the project <P>; set TMPDIR to a folder outside it" }`, where `<P>` is the canonical project and `<B>` is `<P>/sub` or `<P>`. The fake never ran (no record), and the project's entries and `sub`'s entries are as before (`sub` is still empty).
    - Accepted, two sub-cases: `<case>/outside` (an existing folder outside the project) and `<case>/link-out`, a symlink to it. Each gives `Ok(())`. The fake recorded a body path that starts with the canonical `<case>/outside` and holds no `link-out` component, the copy's bytes are `Item 002: x\n`, and after `pr` returns, `<case>/outside` holds no entry.
24. In the `orq` binary, a new file `crates/orq-cli/tests/run_pr_tmpdir.rs` (`run_pr.rs` is locked), with criterion 18's repository, fakes and `PATH`:
    - A relative `TMPDIR` outside the project: orq starts with its current directory at the case root and `TMPDIR=tmp`, where `<case root>/tmp` exists. The ends are as criterion 18: exit 0, nothing on stderr, the same stdout lines, and `pr-body.txt` holds the same bytes. The fake `shipcraft` exits 97 unless the path after `--body` names a file that exists, read from the project, and is not inside the project. Afterwards `<case root>/tmp` holds no entry.
    - A `TMPDIR` inside the project: orq starts in the case root with `TMPDIR` set to the absolute `<project>/ignored/tmp`, which the test creates and which `.gitignore` ignores, so the RED and GREEN steps see a clean tree. orq exits 1. stderr is exactly three lines: `orq refused: shipcraft pr failed`, `Why: the temporary folder <P>/ignored/tmp is inside the project <P>; set TMPDIR to a folder outside it` (`<P>` canonical), and choice 11's Next line for `item/002-rounds-and-sha`. `shipcraft.calls` has no line that is exactly `pr`, `gh.calls` does not exist, and `<project>/ignored/tmp` holds no `orq-pr-body-` entry.

Size: 2 new cases, 25 in all, under this item's cap of 36. They follow the rules above for temporary repositories, fakes, `PATH` and the child's environment.
