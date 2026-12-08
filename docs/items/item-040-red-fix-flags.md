# Item 040: `orq run` locks a fix of a shipped release with `shipcraft red --fix` (0.2 Flow)

Area: run, cli, item-files, shipcraft, git

A Phase 1 gap. AGENTS.md says that when a change fixes behavior a release already shipped, the RED runs `shipcraft red --fix`, with `--reported-at <time>` when the time the defect was first reported is known and `--fixes-release <tag>` when the release that shipped it is known, so the lock records them. Today orq's RED step always runs a plain `shipcraft red`, and the RED prompt says nothing about it. Item 034 had to be run by hand for that reason. This item lets an item file say that it fixes a shipped release. orq then checks the values before any session, tells the RED session the exact command, and runs that command itself when it locks the RED.

Status: draft by Claude for the RED, revised after four reviews (contract, testability, interface, failure modes). Victor delegated the delivery of the 0.2 items autonomously. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the item file says it. Two optional header lines, read by the `Area:` rules: `Fixes release:` with a tag or `unknown`, and `Reported at:` with a time. A `Fixes release:` line makes the item a fix of a shipped release; `unknown` gives a bare `--fix`.
- choice 2: values are checked when the item file is read (the shared `parse`, so `load` and `load_text` agree), so a bad value is refused by `orq run` before the branch and before any session, with the item file refusal orq already prints. The time follows exactly the grammar `shipcraft red` accepts (measured). The tag gets a safe shape only; the project's own tag rule stays Shipcraft's.
- choice 3: after the checkout's reads and before the brief and the branch, orq also checks that the named tag exists in the clone. A missing tag is refused with a Next that says to fetch tags, or to correct the line and commit it on the base. A resumed RED checks it too, with a Next that never asks for an edit on the item's branch.
- choice 4: orq runs `shipcraft red --fix [--reported-at <time>] [--fixes-release <tag>]` through a new default-bodied `ShipcraftRed::red_fix`. An item with no such line keeps the plain `red()` call, byte for byte.
- choice 5: the RED prompt and the RED pack carry one line with the exact command, because a RED session often runs `shipcraft red` and commits itself (the RED brief says so), and then orq never runs it. A repair RED, a GREEN, a fix session and a mechanical session get no new line.
- choice 6: `orq run --dry-run` prints one more line for such an item on the behavior lane. The handover's progress line names the command orq ran. No journal key, no `orq report` or `orq status` change (point 3 is left for later, choice 11).
- choice 7: `shipcraft red --redo` needs nothing new: it refuses `--fix` and keeps the three keys of the lock (measured). `shipcraft red --replace` does need the `--fix` flags again (fact 3); orq never runs it, and its by-hand Next is left for later (open decision (g)).
- choice 8: the interface is additive: three pure types, two `ItemSpec` methods, and two default-bodied port methods. No flag, no journal key, no new crate.
- choice 9: the Area line lists every area the item changes. The task gave `run, item-files, shipcraft`. `git` is added for `GitCli::tag_exists`, `cli` for the binary's test file (as items 037 to 039 do). `run` covers the core's RED step, prompt, pack and plan line. The README and spec-01 edits are docs and name no area.

Open decisions for Victor, raised in the PR:
- (a) orq does not read the lock to check that it records the fix. No Shipcraft command prints a lock's kind (fact 4), and the lock's JSON is Shipcraft's own format. A RED session that runs a plain `shipcraft red` itself leaves a lock with kind `feature`, and the item goes on.
- (b) choice 3 is stricter than Shipcraft for a `vX.Y.Z` tag, which Shipcraft takes without a tag in the clone (fact 2). A release that shipped has a tag, and a typo would otherwise cost a RED session.
- (c) `unknown` is a keyword in any ASCII case, so a tag literally named `unknown` cannot be named. A `Reported at:` line alone is refused: the `Fixes release:` line is the one that makes an item a fix.
- (d) a `Fixes release:` line on an item with `Lane: mechanical` is refused by the item file reader: a fix of a shipped release changes behavior, and the mechanical lane has no lock to record it.
- (e) the tag shape leaves out `/`. A project whose release tags hold a `/` writes `unknown` and loses the release in the lock.
- (f) point 3 (journal, `orq report`, `orq status`) is left out (choice 11).
- (g) item 039's by-hand repair Next (`repairs.rs`, "takes shipcraft red --replace --reason '<why>' instead") does not add the item's `--fix` flags. For a fix item, a person who follows it literally gets a feature lock (fact 3). The text lives in `Recovery`, which holds no `ItemSpec`; a later item (area `resume`) can add `<CMD>`'s flags there with one case.

The file is `docs/items/item-040-red-fix-flags.md`, so the branch is `item/040-red-fix-flags`.

Sources. AGENTS.md (the `--fix` rule, the RED's own commit, the `--replace` repair), `.shipcraft/briefs/red.md` ("Commit the tests, their stubs and the lock in one commit"), docs/roadmap.md (0.1 "Stop and report on any Shipcraft refusal, verbatim"; 0.2 Flow), spec-01 (a state changes only on its fact), spec-04 (three-line refusals, exit codes, a child refused before its first journal row), spec-05 (the `Area:` line; Shipcraft 2.97.0 named as a measured version), ADR-004 (ports and adapters), ADR-010 (items as files), `architecture/blueprint.toml`, item 013 (resume rules), item 023 (the `Area:` line rules, which this item copies), item 034 (choice 7: its RED ran `shipcraft red --fix` by hand), item 035 (`ItemTexts::load_text`), item 039 (the repair RED and `--redo`, and the structure), item 020 (structure). Items 003, 006, 017, 018 and 019 are cited through their code, not their documents. Code read at 1f21f5d (v0.14.0): `crates/orq-core/src/lib.rs` (`dry_run`, `Plan`, `PhasePrompt`, the ports, `checkout_in`, `red_steps`), `crates/orq-core/src/pr/journaled.rs`, `crates/orq-core/src/pr/journaled/resumable.rs` and `resumable/repairs.rs`, `crates/orq-core/src/resume.rs`, `crates/orq-core/src/pack.rs`, `crates/orq-core/src/repair.rs`, `crates/orq-core/src/lock_areas.rs`, `crates/orq-core/src/numbers.rs`, `crates/orq-core/src/status.rs`, `crates/orq-adapter-item-files/src/lib.rs`, `crates/orq-adapter-shipcraft/src/lib.rs`, `crates/orq-adapter-git/src/lib.rs`, `crates/orq-adapter-journal/src/lib.rs` and `crates/orq-cli/src/main.rs`, and the locked tests named below.

## Discovery card

- Problem:
  - An item that fixes shipped behavior gets a lock with kind `feature` when orq locks its RED. Shipcraft's report then does not count it as a fix of that release. The only way out today is to run the RED by hand, as item 034 did.
  - The RED session is not told that the item is a fix. When it locks the RED itself, as its brief says, it runs a plain `shipcraft red` too.
  - Nothing checks a release tag or a report time before the paid RED session. A typo reaches `shipcraft red`, which refuses it with exit 2 after the session (fact 2).
- Success signal, in a temporary git repository with fake `shipcraft`, `codex` and `claude`:
  - An item file with `Fixes release: v0.1.0` and `Reported at: 2026-12-08T10:00-03:00`, and a tag `v0.1.0`: `orq run` runs `shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0` (one argument each), prints `orq: shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0: locked <lock>`, and the RED prompt holds the command.
  - With no tag `v0.1.0`, or with `Reported at: 2026-02-30T10:00-03:00`, `orq run` exits 1 with three lines, and no branch, no agent and no `shipcraft red` ran.
  - An item file with neither line: the same port calls, prompts, packs, progress lines and plan text as before this item.
- Out of this item: see Limits.
- Process:
  - The RED session writes the new test files and the stubs in `orq-core`: `ReleaseTag`, `ReportedAt` and `ShippedFix` with their fields; `ReleaseTag::parse`, `ReportedAt::parse` and `ShippedFix::red_args` are `unimplemented!()`; `ShippedFix`'s `Display` calls `red_args`; `ShippedFix::new`, the accessors, `as_str`, `ItemSpec::with_shipped_fix` and `ItemSpec::shipped_fix` are written in full, with the field defaulting to `None` in `ItemSpec::new`; `ShipcraftRed::red_fix` and `VcsRead::tag_exists` get their default bodies, in full. The new names are exported from the crate root. No adapter changes in the RED. No new crate; `architecture/blueprint.toml` and the `Cargo.toml` files do not change.
  - It may stop without committing. orq then runs `shipcraft red` and commits `test: RED for item 040` (item 006). If the RED commits, the tests, the stubs and the lock go in one commit. This item is a feature, not a fix: a plain `shipcraft red` is right.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` before `shipcraft red` (AGENTS.md).
- Precondition: this file must be in the checkout as `docs/items/item-040-red-fix-flags.md` when the RED runs. Criterion 10 reads it there. No line of its header (before the first `## ` heading) starts with `Fixes release:` or `Reported at:`; every example in this file sits after that heading or inside backticks in the middle of a line. The locked `item_areas.rs` criterion 10 also loads it. The GREEN does not edit this file.

## Measured for this item

Checked on 2026-12-08 (UTC) on macOS 27.2 with git 2.54.0 (Apple Git-157) and shipcraft 2.97.0 (db70f608245d). Facts 1 to 3 and 5 ran in throwaway repositories under the session's scratch folder, deleted afterwards. In the real checkout only reads ran, and `shipcraft status`. No agent and no `gh` ran. Each flag was passed as its own argument (`/bin/sh` word splitting, or one quoted value): zsh does not split an unquoted `$a`, and a first run of fact 1's `--replace` lines that relied on it gave a false exit 2.

1. `shipcraft red`'s arguments (an empty git repository with no `.shipcraft.toml`; exit 1 with `shipcraft refused: there is no .shipcraft.toml at the project root` means the arguments passed; exit 2 prints `shipcraft: error: invalid arguments: red ...; usage: ...` with the usage line `shipcraft red [--redo | --replace --reason <text>] [--base <ref>] [--all] [--fix [--reported-at <time>] [--fixes-release <tag>]]`):
   - `--fix` alone passed. `--reported-at <t>` or `--fixes-release <tag>` without `--fix` was exit 2. An empty value, or a flag with no value, was exit 2. `--fix --fix` was exit 2.
   - `--redo --fix` and `--redo --fix --fixes-release v1.2.3` printed the usage error, exit 2. `--redo` alone passed. `--replace --reason x --fix`, `--fix --replace --reason x` and `--replace --reason rename --fix --fixes-release v1.0.0 --reported-at 2026-10-31T00:36Z` passed.
   - `--fix`, `--reported-at <t>` and `--fixes-release v1.2.3` passed in any order.
   - Times that passed: `2026-10-31T00:36-03:00`, `2026-10-31T00:36:00-03:00`, `2026-10-31T03:36Z`, `2026-10-31T03:36:00Z`, `2026-10-31T00:36+14:00`, `2026-10-31T00:36+15:00`, `2026-10-31T00:36+23:59`, `2026-10-31T00:36-00:00`, `2026-10-31T00:36:00+00:00`, `2024-02-29T00:00Z`, `2000-02-29T00:00Z`, `2026-04-30T00:00Z`, `2026-06-30T00:00Z`, `2026-01-31T00:00Z`, `2026-03-31T00:00Z`, `2026-05-31T00:00Z`, `2026-07-31T00:00Z`, `2026-08-31T00:00Z`, `2026-10-31T00:00Z`, `2026-12-31T00:00Z`, `2026-12-31T23:59:59Z`, `2026-12-31T00:00:59Z`, `0000-01-01T00:00Z`, `9999-12-31T23:59Z`, `2099-01-01T00:00Z`, `1969-01-01T00:00Z`.
   - Times that were exit 2: `2026-10-31T00:36`, `2026-10-31`, `2026-10-31 00:36-03:00`, `2026-10-31T00:36:00.123-03:00`, `2026-13-31T00:36-03:00`, `2026-02-30T00:36-03:00`, `2026-02-29T00:00Z`, `1900-02-29T00:00Z`, `2100-02-29T00:00Z`, `2026-04-31T00:00Z`, `2026-06-31T00:00Z`, `2026-09-31T00:00Z`, `2026-11-31T00:00Z`, `2026-00-10T00:00Z`, `2026-01-00T00:00Z`, `2026-10-31T25:36-03:00`, `2026-10-31T24:00Z`, `2026-12-31T00:60Z`, `2026-10-31T00:36:60-03:00`, `2026-10-31T00:36+24:00`, `2026-10-31T00:36+03:60`, `2026-10-31T00:36+0300`, `2026-10-31T00:36-03`, `2026-10-31t00:36-03:00`, `2026-10-31T00:36z`, `2026-1-31T00:00Z`, `2026-10-31T0:36Z`, `2026-10-31T00:36:0Z`, `2026-10-31T00:36+3:00`, `2026-10-31T00:36+03:0`, `+2026-10-31T00:36Z`, `+026-10-31T00:36Z`, `2026-+1-31T00:36Z`, `2026-10-+1T00:36Z`, `2026-10-31T+1:36Z`, `2026-10-31T00:+6Z`, `2026-10-31T00:36:+0Z`, `2026-10-31T00:36-+3:00`, ` 2026-10-31T00:36Z` (a leading space), `2026-10-31T00:36Z ` (a trailing space) and `2026-10-31T00:36Z` followed by a newline.
   - So the grammar is `YYYY-MM-DDTHH:MM`, an optional `:SS`, then `Z` or `+HH:MM` or `-HH:MM`: every digit field exactly its width of ASCII digits (no sign), four-digit year, a real Gregorian date, hours 00 to 23, minutes and seconds 00 to 59, offset hours 00 to 23 and offset minutes 00 to 59, uppercase `T` and `Z`, no fraction, no space.
2. `--fixes-release` depends on the project:
   - With no `[report] release_tags`, `v2.25.0` passed in a repository with no tag at all, and `v9.9.9` passed with other tags present. `v1.2`, `v2.25`, `v2.25.0.1`, `v01.2.3`, `V2.25.0`, `v2.25.0-rc.1`, `v2.25.0+build.1`, `foo-v1.2.3`, `x` and `shipcraft-orchestrator-v0.2.0` (even with that tag present) were refused, exit 2, before the `.shipcraft.toml` check, with three lines: `shipcraft: --fixes-release x is not a release tag of this project (release tags: vX.Y.Z)`, `Why: report counts a fix only against a release it reads, so this lock would name a release report never counts.`, `Next: pass the tag of the release that shipped the defect, or set [report] release_tags in .shipcraft.toml, then run red again.`
   - `2.25.0` (no `v`) was refused with `shipcraft: --fixes-release 2.25.0 is not a tag in this clone` and a Why about a tag without `v`.
   - With `release_tags = "foo-v*"`, `foo-v1.2.3`, `foo-v9` and `foo-vx` passed with no such tag; `v1.2.3`, `x` and `shipcraft-orchestrator-v0.2.0` were refused with `(release tags: foo-v*)`.
   - These refusals start with `shipcraft: `, not `shipcraft refused: `, and exit 2. `ShipcraftCli::red` maps exit 2 to `Failed { what: "shipcraft red", detail: "exited with 2; stderr: <stderr trimmed>" }`. `Refusal::new` joins a detail's lines with single spaces.
   - This project's `.shipcraft.toml` sets `release_tags = "shipcraft-orchestrator-v*"`, and its tags are `shipcraft-orchestrator-v0.x.y`.
3. A real fix lock. In a project made with `shipcraft init --lang other --command 'sh tests/run.sh {junit}' --glob 'tests/**'`, a tag `v1.0.0`, and a runner that writes one failing JUnit case:
   - `shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v1.0.0` printed `shipcraft: RED locked at .shipcraft/locks/5f55a5209ff0.json: 2 file(s), 1 case(s), 1 failing: t::a`, the line `locked_path` reads. The lock had `"kind": "fix"`, `"reported_at": "2026-12-08T10:00-03:00"` (as written) and `"fixes_release": "v1.0.0"`.
   - After the RED commit, a test change and `shipcraft red --redo`, the lock kept the three keys.
   - A second `shipcraft red --fix --fixes-release v1.0.0` on that branch was refused: `shipcraft refused: there is already an open lock on this branch: .shipcraft/locks/5f55a5209ff0.json`, with `Why: one cycle at a time on the same branch: the current RED has not turned green yet`, `Next: finish the current cycle (the commit where locked cases pass closes the lock), or open the new RED on another branch`, exit 1.
   - Measured by this item's contract review, in the same kind of project: on a committed `shipcraft red --fix --fixes-release v1.0.0` RED with a renamed test, `shipcraft red --replace --reason rename` wrote a new lock with `"kind": "feature"`, `"reported_at": null` and `"fixes_release": null` (the old lock stayed kind `fix`, abandoned). With `--fix --fixes-release v1.0.0` added, the new lock had `"kind": "fix"` and `"fixes_release": "v1.0.0"`.
4. This repository's locks and status:
   - Two locks have `"kind": "fix"`, `"reported_at": null` and `"fixes_release": "shipcraft-orchestrator-v0.2.0"` (format 6, item 034, commit 738d1e6). Every other lock read has `"kind": "feature"`.
   - `shipcraft status` prints the branch, layers, roles, hooks, the AGENTS.md block and `open locks: none`. It prints no lock kind and no version.
5. Tags in git. In a repository with a lightweight tag `light`, an annotated tag `ann`, a tag `shipcraft-orchestrator-v0.2.0` and `git pack-refs --all`: `git show-ref --verify --quiet refs/tags/<name>` exited 0 for the three, 1 for `nope`, 1 for `main` (a branch), and 1 for `-x`. From a linked worktree it exited 0 for `ann`. `GitCli::branch_exists` runs the same command on `refs/heads/<name>` and maps 0, 1 and other exits to `true`, `false` and `Failed { what: "git show-ref", .. }`.
6. The code (read at 1f21f5d):
   - `red_steps` (`lib.rs`) is the only caller of `ShipcraftRed::red`. Its step 16 runs it only when the session left changes, none committed, and no lock among them. A session that committed, or left a lock of its own, never reaches it. Its progress line is `orq: shipcraft red: locked <lock>`. A port error after the branch is `Stage::AfterBranch::tool`: `orq refused: <what> failed`, `Why: <detail>`, and the recovery Next (set aside, switch, delete the branch, or finish by hand).
   - `red_steps` checks the lane (step 2, pure), then calls `begin.checkout(base, vcs)` (steps 3 to 9), then reads the brief (step 10), then creates the branch unless resumed (step 11). With `Begin::fresh` (`run_red`, `run_green`, `run_pr`, `run_item`), `checkout` reads `root`, `current_branch`, `changed_paths`, `is_committed:<item path>`, `branch_exists`, and refuses an item with no file path. The locked core `run_red.rs` criterion 2 pins this list after `roles`, `status`, `load`.
   - `orq run` goes through `run_with_fixes` and `resumable` (`pr/journaled/resumable.rs`): the run lock, the journal and its notices, the session probe, `checkout_in(.., true)` (its step 6), then `interrupted` rows for attempts left open (its step 7), and only then `red_steps` with `Entry::Checked` (checkout already read; `begin.checkout` reads nothing more) or, through `resume`, `Entry::Resumed`.
   - `checkout_in` returns `Resume` when the item's branch is checked out, before any dirty-tree check. `resume_at` (`resume.rs`) then refuses a dirty tree (rule (b), before rule (c)), and resumes at the RED (`ResumeAt::Red`) only with a clean tree, no lock and no commit on the branch (rule (c)). Rule (a) refuses an open lock that `shipcraft red` wrote and no commit took.
   - `dry_run` maps an `ItemError::Unreadable { path, detail }` to `orq refused: item file <path> cannot be read`, `Why: <detail>`, `Next: fix the item file and run again`, before the branch and any session.
   - The item file adapter's private `parse(id, text)` reads the title, `Lane:`, the frozen interface and `Area:` in that order. `ItemSource::load` and `ItemTexts::load_text` (item 035) both call it. The `Area:` pass reads lines before the first unfenced `## ` line, skips one leading byte order mark, needs the key at the start of the line in that case, refuses a second line naming both lines, and escapes a bad name with `escape_debug`.
   - `PhasePrompt::new` and `Pack::new` take the `ItemSpec`. A RED prompt ends with the interface block, a blank line, `Environment variables (names only): <names>` and `Do this phase only, and start no other session.`. A RED pack puts the repair lines, if any, then the names line in its attempt part, after the boundary line; `prefix()` holds the item lines. The production repair pack (`pr/journaled.rs`) sets both `with_green_report` and `with_repair`. The repair RED without a pack uses `RepairPrompt`, which never reads more of the `ItemSpec` than its id, title and interface, and forbids `--replace`. `Plan`'s `Display` prints `orq: lane <lane>` after the project line.
   - `ShipcraftRed` is implemented by 14 test fakes and `ShipcraftCli`; `VcsRead` by many fakes and `GitCli`. Both say "Never gains a required method". No trait of `orq_core` has a method named `red_fix` or `tag_exists`, so a fake that implements several ports under `use orq_core::*` gets no E0034 (item 039's note on `keep`).
   - The word "fix" is taken: `Phase::Fix`, `FixEvidence`, `Pack::with_fix`, `AttemptStart::fix` and the report's `fix attempts` mean a fix round after the PR. This item's names say "shipped fix" and "fixes a shipped release".
   - The journal adapter writes an optional key only for a repair RED start row (`repair`, item 037). The locked `journal_files.rs` pins whole rows (its line 100), and the locked `report.rs` pins a whole attempt object of `orq report --json` (its line 220).
   - `orq status` loads each entry's item file (`status.rs` 520); a file that cannot be read shows `; item file: <why>` (877). The areas `orq run --queue` records in its item lock fall back to the whole project when the file cannot be read (`lock_areas.rs` 45, `main.rs` 718 to 724).
   - `architecture/blueprint.toml` gives the core no external crate, so the time check is written by hand.

## Choices

1. The item file says it (Status choice 1).
   - Key `Fixes release:`, exact case, at the start of a line, by the `Area:` rules for position, fences and the byte order mark. The value is trimmed with `str::trim`. `unknown` in any ASCII case means a fix whose release is not known. Any other value must be a release tag (choice 2).
   - Key `Reported at:`, the same rules. The value, trimmed, must be a time (choice 2).
   - A second line of either key refuses the file, naming both lines, as `Area:` does.
   - A `Reported at:` line with no `Fixes release:` line refuses the file. One line decides whether the item is a fix.
   - A `Fixes release:` line in an item whose lane is mechanical refuses the file (open decision (d)). D4 is checked before D5.
   - Why lines and not a lane: `Lane:` has two values that many locked cases read, and a fix is still a behavior change. Why one keyword and not a third line: a bare `--fix` is rare, and `Fixes release: unknown` says what is missing.
2. The values (Status choice 2).
   - `ReportedAt::parse` takes exactly fact 1's grammar. Shipcraft refuses anything else with exit 2, so a narrower orq would refuse a value Shipcraft takes, and a wider one would let the RED session run for nothing. It keeps the text as written; Shipcraft records it so (fact 3).
   - `ReleaseTag::parse` takes 1 to 100 bytes of ASCII letters, digits, `.`, `-`, `_` and `+`, starting with a letter or a digit, with no `..`, not ending in `.` or `.lock`. It is an allowlist: every other byte is refused. This keeps the value one argument that is never read as a flag (no leading `-`), and inside git's tag names. It does not judge the project's release rule, which lives in `.shipcraft.toml` (fact 2).
   - The checks run in the adapter's shared `parse`, after `Area:`. So `ItemSource::load` and `ItemTexts::load_text` refuse the same files and both set `with_shipped_fix`. A bad value is `ItemError::Unreadable`, so `orq run` refuses it in `dry_run`, before the branch and before any session, and `orq status` shows it as `; item file: <why>` (fact 6). No new refusal text in `orq run` for these.
3. The tag exists (Status choice 3). In `red_steps`, as step 9b: after `begin.checkout` (steps 3 to 9) and before the brief (step 10). When the item has a known release, it calls `VcsRead::tag_exists(<tag>)`, whatever the entry. `false` refuses with T1 (Behavior), before the branch; a resumed entry refuses with T1r, T1 with the resumed Next. A port error is refused as the earlier steps refuse one (`before.tool`). An item with `unknown`, or with no `Fixes release:` line, makes no call.
   - Through `run_red` (`Begin::fresh`), the call comes after the checkout's five reads. Through `orq run` (`resumable`), it comes after the run lock, the journal, the probe, `checkout_in` and the `interrupted` rows of step 7, and still before the brief, the branch, any attempt row of this run and any session. One place serves both paths; the locked order of `run_resumable` does not change.
   - A resumed RED (`Entry::Resumed`) checks it too. The journal is shared in the common dir and outlives branches and worktrees, so neither the branch nor an earlier RED attempt of the item proves today's tag: a line corrected on the base after a failed attempt reaches a fresh `--worktree` run, whose inner run resumes at red (review of PR 60). On the item's branch T1's Next would make the tree dirty, which rule (b) then refuses, so the run would loop (fact 6); T1r's Next sends the edit to the base and starts the branch over, which has no commit yet. `shipcraft red --fix` still judges the tag after the session.
4. The lock (Status choice 4). Step 16 calls `red_fix(&fix)` for an item with a shipped fix, and `red()` otherwise. The adapter runs `shipcraft red` with `ShippedFix::red_args()`, each its own argument, in the order of Shipcraft's usage line: `--fix`, `--reported-at <time>`, `--fixes-release <tag>`. Everything else is as `red()`: stdin closed, no session marker, the `RED locked at` line, exit 1 refusals verbatim, other exits `Failed`, with `what` `shipcraft red --fix`. The default body of `red_fix` fails rather than call `red()`, so a port that cannot pass `--fix` never gives a fix item a feature lock.
   - The core spells the flags because the prompt line, the plan line and the handover line show the same command (precedent: `repair_lines` names `shipcraft red --redo`). The adapter only passes `red_args()` through. This is not an ADR-004 breach: no Shipcraft call moves into the core.
5. A refusal after the session. When Shipcraft refuses the tag after the RED session (fact 2: a tag that exists but does not match `release_tags`), the person sees `orq refused: shipcraft red --fix failed`, Shipcraft's three lines in the Why, joined, and the recovery Next. The RED's files stay in the working tree. This is rare after choice 3, and orq cannot judge the project's rule without reading Shipcraft's config. LINE tells the session the same: leave the files uncommitted and unlocked when Shipcraft refuses, so the person sees the refusal.
6. The prompt and the pack (Status choice 5). One line, LINE (Behavior), with the exact command. In a RED `PhasePrompt`, after the interface block and its blank line, followed by a blank line. In a `Red` pack without `with_repair`, right before the names line, followed by a blank line; it is in the attempt part, so `prefix()` and its cache stay as they are. A GREEN, a fix, a mechanical pack and a repair RED (a `Red` pack with `with_repair`, or `RepairPrompt`) get nothing: `--redo` takes no `--fix` and keeps the lock's keys (facts 1 and 3).
7. What a person sees (Status choice 6). `orq run --dry-run` prints `orq: fixes a shipped release: <command>` right after `orq: lane behavior`, for a spec on the behavior lane only. On the mechanical lane the core ignores `shipped_fix()`: no plan line, and `red_steps`' lane check refuses as today. The item file reader's D5 is the only refusal of that pair; another `ItemSource` that hands the core such a spec gets today's mechanical behavior. The handover prints `orq: <command>: locked <lock>` in place of `orq: shipcraft red: locked <lock>`. `<command>` is `ShippedFix`'s `Display`.
8. Nothing changes for an item with neither line: the same port calls in the same order, the same prompt bytes and pack versions, the same journal rows, the same progress lines and the same plan text. Criteria 4 to 8 hold a control for it.
9. Names. "Shipped fix" everywhere in code, "fixes a shipped release" in output, so nothing reads as a fix round (fact 6).
10. The repair needs nothing new (Status choice 7). `ShipcraftRedo::redo` stays `shipcraft red --redo`. `RepairPrompt` does not change. orq never runs `--replace`; its by-hand Next is open decision (g).
11. Point 3 is left out (open decision (f)). A journal key would follow the `repair` precedent (present only when set), but its only reader would be `orq report`, whose JSON attempt object is pinned whole by a locked case, and Shipcraft's own report already counts fixes from the lock. `orq status` shows a bad line already. A later item can add the key and the report line with declared edits.
12. Size. 17 cases toward the cap of 24, no locked case edited.

## Behavior

### Pure (`orq-core`)

- `ReleaseTag::parse(text)`: `Some` when choice 2's tag rule holds for `text` as given (not trimmed); `as_str()` gives `text`.
- `ReportedAt::parse(text)`: `Some` when fact 1's grammar holds for `text` as given; `as_str()` gives `text`. Every digit field is ASCII digits only, exactly its width, no sign. A year is a leap year when it divides by 4 and not by 100, or divides by 400. April, June, September and November have 30 days.
- `ShippedFix::new(release, reported_at)`; `release()` and `reported_at()` give them back.
- `ShippedFix::red_args()`: `["--fix"]`, then `["--reported-at", <time>]` when known, then `["--fixes-release", <tag>]` when known.
- `ShippedFix`'s `Display`: `shipcraft red` and each of `red_args()`, joined by single spaces. CMD below is that text.
- `ItemSpec::with_shipped_fix(fix)` sets it (a later call replaces it); `ItemSpec::shipped_fix()` gives it, `None` unless set.

### `parse` (`orq-adapter-item-files`, shared by `ItemFiles::load` and `ItemTexts::load_text`)

After the title, `Lane:`, interface and `Area:` checks, one pass over the header lines (choice 1's rules). For each line in order: a `Fixes release:` line is first checked against an earlier one (D3), then its value (D1); a `Reported at:` line likewise (D3, then D2). After the pass: a `Reported at:` line with no `Fixes release:` line is D4 (at the `Reported at:` line); then a `Fixes release:` line with the mechanical lane is D5 (at the `Fixes release:` line). With a `Fixes release:` line, the spec gets `with_shipped_fix(ShippedFix::new(<tag or None for unknown>, <time or None>))`.

The new `ItemError::Unreadable` details, exact (`<v>` is the trimmed value's `escape_debug()`, `<n>` the line, `<m>` the first line):
- D1: ``line <n>: release `<v>` is not `unknown` or 1 to 100 ASCII letters, digits, `.`, `-`, `_` and `+` starting with a letter or digit, with no `..`, not ending in `.` or `.lock` ``
- D2: ``line <n>: time `<v>` is not a time like 2026-10-31T00:36-03:00: a real date, `T`, hours and minutes, optional seconds, then `Z` or an offset like `-03:00`; remove the line when the time is not known``
- D3: ``line <n>: a second `Fixes release:` line (the first is line <m>)``, and the same with `Reported at:`.
- D4: ``line <n>: a `Reported at:` line needs a `Fixes release:` line (its value may be `unknown`)``
- D5: ``line <n>: a `Fixes release:` line needs the behavior lane: a fix of a shipped release changes behavior``

(The outer backticks above only quote the text; the detail has no space before or after it.)

### The RED step (`orq-core`, `red_steps`)

- Step 9b, after `begin.checkout` and before the brief: when `spec.shipped_fix()` has a release `<tag>`, `ports.vcs.tag_exists(<tag>)`, resumed or not. `Ok(false)` is T1, or T1r for a resumed entry; `Err(e)` is `before.tool(e)`.
- T1, with `<id>`, `<tag>`, `<path>` (the item's path; `checkout` has refused an item with none) and `<base>`:
  - `orq refused: item <id> names release <tag> in its Fixes release: line, and this clone has no tag <tag>`
  - `Why: the lock records that release, and a release with no tag in this clone is a typo or a tag not fetched yet`
  - `Next: fetch the project's tags (git fetch --tags), or write in the Fixes release: line of <path> the tag of the release that shipped the defect, or unknown, and commit it on <base>, then run again`
- Step 16: `ports.red.red_fix(fix)` when `spec.shipped_fix()` is `Some(fix)`, else `ports.red.red()`; its progress line is `orq: <CMD>: locked <lock>`, else unchanged. Its error is `after.tool(e)`, as today.
- LINE, with `<CMD>`: ``This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `<CMD>`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and orq runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why.``

### `PhasePrompt`, `Pack` and `Plan` (`orq-core`)

- `PhasePrompt` for `Phase::Red` of a spec with a shipped fix: LINE and an empty line right before `Environment variables (names only): `. `Phase::Green`: unchanged.
- `Pack` of kind `Red` without `with_repair`: LINE and an empty line right before the names line, in the attempt part. Other kinds, and a `Red` pack with `with_repair`: unchanged. `prefix()`: unchanged.
- `Plan`'s `Display`, for a spec on the behavior lane: `orq: fixes a shipped release: <CMD>` right after `orq: lane behavior`. On the mechanical lane: unchanged.

### The adapters

- `ShipcraftCli::red_fix(fix)`: `shipcraft red` with `fix.red_args()`, as choice 4 says. Errors as `red()`'s, with `what` `shipcraft red --fix`: `<project> is not a directory`, `cannot run <program>: <e>`, `exited with 0 without a `RED locked at` line; stdout: <stdout trimmed>`, `exited with 1 without a refusal; stderr: <stderr trimmed>`, `exited with <code>; stderr: <stderr trimmed>`, `ended by a signal; stderr: <stderr trimmed>`. A missing program is `Missing { program }`.
- `GitCli::tag_exists(name)`: `git show-ref --verify --quiet refs/tags/<name>`; exit 0 `true`, exit 1 `false`, other `Failed { what: "git show-ref", detail }` with `branch_exists`'s detail.

### The command line

No change in `orq-cli`'s code: `run_item` already passes `ShipcraftCli` and `GitCli`. The GREEN adds one sentence on the two lines to README's item-file paragraph (next to `Area:`), naming Shipcraft 2.97.0 as the version measured, and one bullet to spec-01's Behavior. Those are Markdown, not locked.

## Limits and open points for later items (not tested here)

- orq does not check the lock's kind (open decision (a)). A RED session that ignores LINE and runs a plain `shipcraft red` itself leaves a feature lock.
- A by-hand repair that needs `--replace` must add the item's `--fix` flags (fact 3). Item 039's by-hand Next names a plain `shipcraft red --replace --reason '<why>'`, so for a fix item it gives a feature lock. Left for a later item (open decision (g)). orq itself never runs `--replace` (`RepairPrompt` forbids it).
- Shipcraft's project rule for tags (`vX.Y.Z` or `release_tags`) is checked only by `shipcraft red`, after the RED session (choice 5).
- `shipcraft red --fix` was measured on Shipcraft 2.97.0; the first version that takes it is not known, and orq checks no version (`shipcraft status` prints none, fact 4). With an older Shipcraft, step 16 fails after the RED session (`orq refused: shipcraft red --fix failed`, the usage error in the Why, the recovery Next) and the RED's files stay on the item's branch. To finish: update Shipcraft, run CMD on that branch, and commit the tests, stubs and lock as AGENTS.md says.
- T1r, for a resumed entry, with `<branch>` the item's branch: T1's first two lines, then
  - `Next: fetch the project's tags (git fetch --tags) and run again, or write in the Fixes release: line of <path> the tag of the release that shipped the defect, or unknown, and commit it on <base>, not on <branch>; then, as <branch> has no commit yet, delete it if it still exists (git switch <base> && git branch -D <branch>, or, in a worktree, git worktree remove it first), then run again`
- `orq run --dry-run` prints the line but does not check the tag: `dry_run` has no `VcsRead`.
- No journal key, no `orq report` text or JSON, no `orq status` text (choice 11).
- A tag with `/` cannot be named (open decision (e)), nor a tag literally named `unknown` (open decision (c)). A future `Reported at:` time is taken, as Shipcraft takes it (no clock in the check).
- The GREEN and fix prompts do not say that the item is a fix: neither runs `shipcraft red`.
- An edit of the two lines after the RED commit changes nothing for that lock.
- A resumed RED (item 013's rule (c): the item's branch checked out, clean, no lock, no commit) checks the tag too and refuses with T1r (choice 3). The locked cases do not cover it: the copied core `run_red.rs` fake enters only through `Begin::fresh`. The unlocked `crates/orq-cli/tests/run_shipped_fix_resumed.rs` covers it through the binary: a fresh `--worktree` run after a failed RED attempt, the item's branch checked out with the tag missing, and with the tag present.
- A run stopped between step 16 and the RED commit leaves a lock that already records the fix. Item 013's rule (a) refuses it, and either of its Next paths keeps the three keys (commit the lock) or writes them again (a new RED runs `red_fix` again).
- With `--worktree` (every `orq queue` child), the outer run loads the item file from the project before it adds the worktree, so D1 to D5 refuse before the add. The inner run resumes at red, so the refusal is T1r, after the add: item 017's step 8 then removes the worktree and the branch it made and prints its line (`follow the refusal's Next on main ..., then run orq run <project> <id> --worktree`), which is why T1r deletes the branch only if it still exists. The inner run reads the item file at the worktree's start commit, so a corrected line must be committed on `main` first, as T1r's Next says.
- D1 to D5 come before any journal row. T1 comes before any attempt row of this run, but after the `interrupted` rows `orq run`'s step 7 may append for attempts an earlier run left open. So `orq status` shows such an item as `can start (fresh)`, with `; item file: <why>` for D1 to D5 and no reason for T1 (spec-04), and `orq queue` may start it again and log the same refusal.
- An item file that D1 to D5 refuse holds the whole project in the queue's item lock until its child refuses (item 035's fallback, fact 6).
- The live check, by hand after the GREEN, recorded in the PR, in fact 3's throwaway project with Shipcraft's real hooks, a tag `v1.0.0`, and an item file with `Fixes release: v1.0.0` and `Reported at: 2026-12-08T10:00-03:00`:
  - run 1: a fake `codex` that writes a failing test and no lock; `orq run <project> <item>` past the RED commit; check that the committed lock has `"kind": "fix"`, `"reported_at": "2026-12-08T10:00-03:00"` and `"fixes_release": "v1.0.0"`;
  - run 2 (the main path, open decision (a)): a fake `codex` that takes the command between the backticks of LINE from its prompt, runs it, and commits the tests and the lock itself; check the same three keys in the committed lock.

## Frozen interface

```rust
// crates/orq-core (new public items, exported from the crate root; existing signatures do
// not change). `ItemSpec` gains a private field `shipped_fix: Option<ShippedFix>`, `None`
// in `ItemSpec::new`; its derives (`Debug, Clone, PartialEq, Eq`) do not change.

/// Item 040: the tag an item file's `Fixes release:` line names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseTag { /* private */ }
impl ReleaseTag {
    /// 1 to 100 bytes of ASCII letters, digits, `.`, `-`, `_` and `+` (every other byte is
    /// refused); the first a letter or a digit; no `..`; not ending in `.` or `.lock`. Not
    /// trimmed. `None` otherwise.
    pub fn parse(text: &str) -> Option<ReleaseTag>;
    pub fn as_str(&self) -> &str;
}

/// Item 040: the time an item file's `Reported at:` line gives, kept as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedAt { /* private */ }
impl ReportedAt {
    /// `YYYY-MM-DDTHH:MM`, an optional `:SS`, then `Z`, `+HH:MM` or `-HH:MM`: each digit
    /// field exactly its width of ASCII digits, no sign; a real Gregorian date, hours and
    /// offset hours 00 to 23, minutes, seconds and offset minutes 00 to 59, uppercase `T`
    /// and `Z`. Not trimmed. `None` otherwise.
    pub fn parse(text: &str) -> Option<ReportedAt>;
    pub fn as_str(&self) -> &str;
}

/// Item 040: the item fixes behavior a release already shipped (AGENTS.md: its RED runs
/// `shipcraft red --fix`). Not a fix round (`Phase::Fix`, `FixEvidence`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShippedFix { /* private */ }
impl ShippedFix {
    pub fn new(release: Option<ReleaseTag>, reported_at: Option<ReportedAt>) -> ShippedFix;
    pub fn release(&self) -> Option<&ReleaseTag>;
    pub fn reported_at(&self) -> Option<&ReportedAt>;
    /// `--fix`, then `--reported-at <time>` when known, then `--fixes-release <tag>` when
    /// known; one element each.
    pub fn red_args(&self) -> Vec<String>;
}
/// `shipcraft red` and each of `red_args()`, joined by single spaces.
impl std::fmt::Display for ShippedFix { /* .. */ }

impl ItemSpec {
    /// Item 040: from the item file's `Fixes release:` and `Reported at:` lines. Replaces
    /// the current one.
    pub fn with_shipped_fix(self, fix: ShippedFix) -> ItemSpec;
    /// `None` unless `with_shipped_fix` set one.
    pub fn shipped_fix(&self) -> Option<&ShippedFix>;
}

/// Port: `shipcraft red`. Never gains a required method.
pub trait ShipcraftRed {
    fn red(&self) -> Result<String, ToolError>;
    /// Item 040: `shipcraft red` with `fix.red_args()`, and the lock path it prints, as `red`.
    fn red_fix(&self, fix: &ShippedFix) -> Result<String, ToolError> {
        let _ = fix;
        Err(ToolError::Failed {
            what: "shipcraft red --fix".into(),
            detail: "this ShipcraftRed port does not run shipcraft red --fix".into(),
        })
    }
}

/// Port: what orq reads from version control. Never gains a required method.
pub trait VcsRead {
    // the existing methods, unchanged.

    /// Item 040: whether `refs/tags/<name>` exists.
    fn tag_exists(&self, name: &str) -> Result<bool, ToolError> {
        let _ = name;
        Err(ToolError::Failed {
            what: "git show-ref".into(),
            detail: "this VcsRead port does not read tags".into(),
        })
    }
}

// Exact texts, `<..>` filled in as the Behavior says (`<v>` is the trimmed value's
// `escape_debug()`):
//   D1: line <n>: release `<v>` is not `unknown` or 1 to 100 ASCII letters, digits, `.`, `-`, `_` and `+` starting with a letter or digit, with no `..`, not ending in `.` or `.lock`
//   D2: line <n>: time `<v>` is not a time like 2026-10-31T00:36-03:00: a real date, `T`, hours and minutes, optional seconds, then `Z` or an offset like `-03:00`; remove the line when the time is not known
//   D3: line <n>: a second `Fixes release:` line (the first is line <m>)
//       line <n>: a second `Reported at:` line (the first is line <m>)
//   D4: line <n>: a `Reported at:` line needs a `Fixes release:` line (its value may be `unknown`)
//   D5: line <n>: a `Fixes release:` line needs the behavior lane: a fix of a shipped release changes behavior
//   T1: orq refused: item <id> names release <tag> in its Fixes release: line, and this clone has no tag <tag>
//       Why: the lock records that release, and a release with no tag in this clone is a typo or a tag not fetched yet
//       Next: fetch the project's tags (git fetch --tags), or write in the Fixes release: line of <path> the tag of the release that shipped the defect, or unknown, and commit it on <base>, then run again
//   LINE: This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `<CMD>`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and orq runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why.
//   plan line (behavior lane only): orq: fixes a shipped release: <CMD>
//   handover line: orq: <CMD>: locked <lock>
// <CMD> is `ShippedFix`'s `Display`, for example
//   shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0

// crates/orq-adapter-shipcraft: `impl ShipcraftRed for ShipcraftCli` gains `red_fix`.
// crates/orq-adapter-git: `impl VcsRead for GitCli` gains `tag_exists`.
// crates/orq-adapter-item-files: no new public item; the private `parse`, shared by
// `ItemFiles::load` and `ItemTexts::load_text`, sets `with_shipped_fix`, and its errors
// stay `ItemError::Unreadable` with details D1 to D5.
```

No other signature changes. `PhasePrompt::new`, `Pack::new`, `dry_run`, `run_red`, `run_item` and the other entry points keep their signatures; the new lines come from the `ItemSpec`. `ShipcraftRedo`, `RepairPrompt`, the repair's Next texts and the journal's keys do not change. `orq run`'s flags, usage lines and exit codes do not change.

## Acceptance criteria (countable)

Shared names. `TAG` = `v0.1.0`. `AT` = `2026-12-08T10:00-03:00`. `fix()` = a test helper returning `ShippedFix::new(ReleaseTag::parse(TAG), ReportedAt::parse(AT))`. `CMD` = `shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0`. `LINE(c)` = the Behavior's LINE with `<CMD>` = `c`. `PATH` = `docs/items/item-002-rounds-and-sha.md`. `BRANCH` = `item/002-rounds-and-sha`. `LOCK` = `.shipcraft/locks/66a3beb6a1da.json`. `T1` = the Behavior's T1 for item `002`, `TAG`, `PATH` and base `main`. `D1(n, v)` to `D5(n)` = the Behavior's details. `RECOVERY` = `Next: set aside the session's files (git stash push --include-untracked), then git switch main && git branch -D item/002-rounds-and-sha to start over (this drops any commit on item/002-rounds-and-sha), or finish the item by hand on item/002-rounds-and-sha`.

### In `orq-core`, pure (`crates/orq-core/tests/shipped_fix.rs`)

1. `ReleaseTag::parse`.
   - `Some`, with `as_str()` the input: `v0.1.0`, `shipcraft-orchestrator-v0.2.0`, `1.0`, `a`, `V2.25.0+build.1`, `rel_2026.12`, `lock`, `v1.locks`, and 100 `a`s.
   - (boundary) `None`: the empty text, `-v1`, `.v1`, `_v1`, `+v1`, `v1..2`, `v1.`, `v1.lock`, `v 1`, ` v1`, `v1 `, `v1/2`, `v1~1`, `v1:2`, `v1^`, `v1*`, `v1@2`, `v1\2` (one backslash), `v1?`, `v1[2`, `v1,2`, `v1=2`, `v1#2`, `é1`, `v1\n`, and 101 `a`s.
2. `ReportedAt::parse`.
   - `Some`, with `as_str()` the input: each time that passed in fact 1.
   - (boundary) `None`: each time that was exit 2 in fact 1 (among them the signed fields `+026-10-31T00:36Z` to `2026-10-31T00:36-+3:00`, the one-digit fields `2026-10-31T00:36:0Z`, `2026-10-31T00:36+3:00` and `2026-10-31T00:36+03:0`, the 30-day months `2026-04-31T00:00Z`, `2026-06-31T00:00Z`, `2026-09-31T00:00Z` and `2026-11-31T00:00Z`, and ` 2026-10-31T00:36Z`, `2026-10-31T00:36Z ` and `2026-10-31T00:36Z\n`), and the empty text.
3. `ShippedFix`, `ItemSpec` and the port defaults.
   - `red_args()`: `fix()` gives `["--fix", "--reported-at", AT, "--fixes-release", TAG]`; with `None` for the time, `["--fix", "--fixes-release", TAG]`; with `None` for the release, `["--fix", "--reported-at", AT]`; with both `None`, `["--fix"]`. Each `to_string()` is `shipcraft red` and those, joined by single spaces; `fix().to_string()` is `CMD`.
   - `fix().release()` is `ReleaseTag::parse(TAG).as_ref()` and `fix().reported_at()` is `ReportedAt::parse(AT).as_ref()`.
   - `spec` = `ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))` has `shipped_fix()` `None`. `spec.clone().with_shipped_fix(fix())` has `shipped_fix()` `Some(&fix())`, and it differs from `spec`. A second `with_shipped_fix(ShippedFix::new(None, None))` replaces it.
   - (boundary) A `Bare` that implements only `ShipcraftRed::red`: `Bare.red_fix(&fix())` is `Err(Failed { what: "shipcraft red --fix", detail: "this ShipcraftRed port does not run shipcraft red --fix" })`. A `NoTags` that implements only `VcsRead`'s required methods (each `unimplemented!()`): `NoTags.tag_exists(TAG)` is `Err(Failed { what: "git show-ref", detail: "this VcsRead port does not read tags" })`.
4. `PhasePrompt`. `spec` as in criterion 3, `fixed` = `spec.clone().with_shipped_fix(fix())`. `plain` = `PhasePrompt::new(Phase::Red, "brief", &spec, PATH).with_env_names(&["B", "A"]).to_string()`.
   - The same prompt for `fixed` equals `plain.replacen("Environment variables (names only): ", &format!("{}\n\nEnvironment variables (names only): ", LINE(CMD)), 1)`, and `plain` holds no `shipped`.
   - (boundary) With `ShippedFix::new(None, None)`, the line is `LINE("shipcraft red --fix")` at the same place.
   - (boundary) `Phase::Green`: the prompt for `fixed` equals the prompt for `spec`.
5. `Pack`. `red(s)` = `Pack::new(PackKind::Red, s, PATH).with_rules("r").with_blueprint("b").with_brief("brief").with_env_names(&["A"])`.
   - `red(&fixed).text()` equals `red(&spec).text()` with `LINE(CMD)` and an empty line inserted right before its line `Environment variables (names only): A`. `red(&fixed).prefix()` equals `red(&spec).prefix()`, and the versions differ.
   - (boundary) `red(s).with_green_report("Test: t::b\nThe item says 4.").with_repair(LOCK, None)`: the text for `fixed` equals the text for `spec`.
   - (boundary) Kinds `Green` (with `with_red(LOCK, None)`), `Mechanical`, and `Fix` (with `with_fix(&ci(), 1, 2)`, `ci()` copied from the locked `pack.rs`): the text for `fixed` equals the text for `spec`.
6. `Plan`. A fake that implements `ShipcraftRead` (roles: red codex with model `gpt-6.1-sol` and effort `medium`, green claude; status `ProjectStatus::new("main", &[])`) and `ItemSource` (giving one spec). `dry_run("project", "002", ..)`:
   - with `fixed`: its `to_string()` equals the one with `spec` with `orq: fixes a shipped release: CMD\n` inserted right after `orq: lane behavior\n`;
   - (boundary) with `spec`: its text holds no `shipped`;
   - (boundary) with `ItemSpec::new("002", "A title", Lane::Mechanical, None).with_shipped_fix(fix())`: its text equals the one for that spec without `with_shipped_fix`, and holds no `shipped`.

### In `orq-core`, the RED step (`crates/orq-core/tests/shipped_fix_red.rs`)

The `Fake` and helpers of the locked `run_red.rs` are copied (`paths`, `codex`, `claude`, `pop`, `queue`, `recovery`, `refusal`, `no_writes`, `expected`). The copy adds `tags: RefCell<VecDeque<Result<bool, ToolError>>>` (default `[Ok(true)]`) and `red_fix: Result<String, ToolError>` (default `Ok(LOCK.into())`). `tag_exists(name)` logs `tag_exists:<name>` and pops `tags`; `red_fix(fix)` logs `red_fix:<fix.red_args() joined by spaces>` and returns `red_fix`. `f.spec` is the copied spec `.with_shipped_fix(fix())` unless a case says otherwise. `HANDOVER` = `orq: CMD: locked LOCK`. These cases enter through `run_red` (`Begin::fresh`).

7. The handover runs `shipcraft red --fix`. `f.dirty = [[], [TEST], []]` (the locked criterion 3's tree).
   - `f.calls()` is exactly: `roles`, `status`, `load`, `root`, `current_branch`, `changed_paths`, `is_committed:PATH`, `branch_exists`, `tag_exists:v0.1.0`, `brief`, `create_branch`, the first three progress lines, `run`, the fourth, `current_branch`, `changed_since`, `changed_paths`, `red_fix:--fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0`, `HANDOVER`, `stage_all`, `commit`, `orq: commit: test: RED for item 002`, `changed_paths`, `changed_since`, `status`, then the last three progress lines. No `red`.
   - The progress lines are `expected('c', "exit 0", &claude())` with `orq: shipcraft red: locked LOCK` replaced by `HANDOVER`.
   - The one request's prompt is `PhasePrompt::new(Phase::Red, BRIEF, &f.spec, PATH).to_string()`, and it holds `LINE(CMD)` once.
   - (boundary) With `ShippedFix::new(None, ReportedAt::parse(AT))`: no `tag_exists` call; `red_fix:--fix --reported-at 2026-12-08T10:00-03:00`; the line `orq: shipcraft red --fix --reported-at 2026-12-08T10:00-03:00: locked LOCK`.
8. A session that locks the RED itself, and the control.
   - `f.self_committed()`: `tag_exists:v0.1.0` right after `branch_exists` and before `brief`; no `red`, `red_fix`, `stage_all` or `commit`; the progress lines are `expected('a', "exit 0", &claude())`; the request's prompt holds `LINE(CMD)`.
   - (control) The spec without a shipped fix and `f.dirty = [[], [TEST], []]`: no `tag_exists` and no `red_fix` call, one `red` call, the progress lines `expected('c', "exit 0", &claude())`, and a prompt with no `shipped`.
9. Refusals.
   - (a) `tags = [Ok(false)]`: the refusal's text is T1's three lines; no progress; `no_writes`; `f.calls()` is `roles`, `status`, `load`, `root`, `current_branch`, `changed_paths`, `is_committed:PATH`, `branch_exists`, `tag_exists:v0.1.0`; no `brief`, `create_branch` or `red_fix`.
   - (b) `tags = [Err(Failed { what: "git show-ref", detail: "exit 128" })]`: `orq refused: git show-ref failed`, `Why: exit 128`, `Next: fix what git show-ref reported, then run again`; the same calls.
   - (c) `f.dirty = [[], [TEST], []]` and `red_fix = Err(Failed { what: "shipcraft red --fix", detail: "exited with 2; stderr: shipcraft: x" })`: `orq refused: shipcraft red --fix failed`, `Why: exited with 2; stderr: shipcraft: x`, RECOVERY (checked with `refusal(.., true)`); no `stage_all` or `commit`.

### In `orq-adapter-item-files` (`crates/orq-adapter-item-files/tests/item_shipped_fix.rs`)

The `Temp`, `load` and `bad` of the locked `item_areas.rs` are copied (folder prefix `item040-`). `shipped(text)` = `load(&temp, text).unwrap().shipped_fix().cloned()`.

10. Lines that load.
    - `# T\nFixes release: v0.1.0\nReported at: 2026-12-08T10:00-03:00\n## Body\n`: `Some(fix())`.
    - `# T\nReported at:  2026-12-08T10:00-03:00 \nFixes release:   v0.1.0  \n`: `Some(fix())` (order free, values trimmed).
    - `# T\nFixes release:v0.1.0\n` (no space after the colon): `Some(ShippedFix::new(ReleaseTag::parse(TAG), None))`.
    - `Fixes release: unknown`, `Fixes release: UNKNOWN` and `Fixes release: Unknown`, each after `# T`: `Some(ShippedFix::new(None, None))`.
    - `\u{FEFF}Fixes release: v0.1.0\n# T\n`: `Some(ShippedFix::new(ReleaseTag::parse(TAG), None))`.
    - With `Area: cli` and `Lane: behavior` in the same header: the areas are `["cli"]` and the fix is `Some(fix())`.
    - `ItemFiles::new(<temp root>).load_text("docs/items/item-002-x.md", "# T\nFixes release: v0.1.0\n")` (as the locked `item_texts.rs` builds one): `shipped_fix()` is `Some(&ShippedFix::new(ReleaseTag::parse(TAG), None))`; and `load_text` of `"# T\nFixes release: -v1\n"` is `Err(ItemError::Unreadable { path: "docs/items/item-002-x.md", detail: D1(2, "-v1") })`.
    - (boundary) `None`: no line; the line inside a ```` ``` ```` fence; the line after `## Body`; ` Fixes release: v0.1.0` (indented); `fixes release: v0.1.0` (lower case key).
    - (boundary) The repository's own `docs/items/item-040-red-fix-flags.md`, loaded from the workspace root as the locked `item_areas.rs` criterion 10 does: `shipped_fix()` is `None`.
11. Lines that refuse, each `bad(&temp, text, detail)`:
    - `# T\nFixes release: -v1\n`: `D1(2, "-v1")`. `# T\nFixes release:\n`: `D1(2, "")`. `# T\nFixes release: v1 2\n`: `D1(2, "v1 2")`. `# T\nFixes release: v1\u{7}\n`: `D1(2, "v1\\u{7}")`.
    - `# T\nFixes release: v0.1.0\nReported at: 2026-02-30T00:36-03:00\n`: `D2(3, "2026-02-30T00:36-03:00")`. `# T\nFixes release: unknown\nReported at: 2026-10-31T00:36\n`: `D2(3, "2026-10-31T00:36")`.
    - `# T\nFixes release: v1\nFixes release: v2\n`: ``line 3: a second `Fixes release:` line (the first is line 2)``. `# T\nFixes release: v1\nReported at: 2026-10-31T03:36Z\nReported at: 2026-10-31T03:36Z\n`: ``line 4: a second `Reported at:` line (the first is line 3)``.
    - `# T\nReported at: 2026-12-08T10:00-03:00\n`: `D4(2)`.
    - `# T\nLane: mechanical\nFixes release: v0.1.0\n`: `D5(3)`. `# T\nLane: mechanical\nFixes release: unknown\n`: `D5(3)`.
    - (boundary, order) `# T\nArea: a b\nFixes release: -v1\n`: the locked `Area:` detail for line 2. `# T\nFixes release: -v1\nFixes release: v1\n`: `D1(2, "-v1")`. `# T\nFixes release: v1\nFixes release: -v1\n`: the second-line detail for line 3. `# T\nReported at: x\n`: `D2(2, "x")`, not D4. `# T\nLane: mechanical\nReported at: 2026-10-31T03:36Z\n`: `D4(3)`, not D5.

### In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/shipcraft_red_fix.rs`)

The `fake` of the locked `shipcraft_redo.rs` is copied. `OUT` = `shipcraft: red ran every suite: case without file\nshipcraft: RED locked at .shipcraft/locks/5f55a5209ff0.json: 2 file(s), 1 case(s), 1 failing: t::a\nshipcraft: commit the lock with the tests; the hook checks the RED commit.\n`. `TAGERR` = fact 2's three lines for `v0.1.0` and `(release tags: foo-v*)`, each ending in `\n`.

12. Arguments and the lock.
    - `fake(&c, OUT, "", 0).with_session_marker("ORQ_SESSION", "040-marker").red_fix(&fix())` is `Ok(".shipcraft/locks/5f55a5209ff0.json")`; `args` is `red\n--fix\n--reported-at\n2026-12-08T10:00-03:00\n--fixes-release\nv0.1.0\n`; `stdin` is empty; `marker` is not `040-marker`.
    - With `ShippedFix::new(None, None)`: `args` is `red\n--fix\n`.
    - (boundary) Exit 0 with stdout `shipcraft: done\n`: `Err(Failed { what: "shipcraft red --fix", detail: "exited with 0 without a `RED locked at` line; stdout: shipcraft: done" })`.
13. Errors.
    - Exit 2 with stderr `TAGERR`: `Err(Failed { what: "shipcraft red --fix", detail: format!("exited with 2; stderr: {}", TAGERR.trim_end()) })`.
    - Exit 1 with fact 3's open-lock refusal on stderr: `Err(Refused(r))` with `r.text()` that refusal, trailing newline dropped.
    - (boundary) Exit 1 with stderr `boom\n`: `Failed` with detail `exited with 1 without a refusal; stderr: boom`. A program path that does not exist: `Err(Missing { program: <that path> })`. A project path that is not a directory: `Failed` with detail `<path> is not a directory`.

### In `orq-adapter-git` (`crates/orq-adapter-git/tests/git_tag_exists.rs`)

14. `tag_exists`. `Case` from `fixtures/run_support.rs` and the `adapter` of the locked `git_tags.rs`, after `c.baseline()`:
    - `git tag v0.1.0`, `git tag -a ann -m ann`, `git tag shipcraft-orchestrator-v0.2.0`, `git pack-refs --all`: `Ok(true)` for the three.
    - (boundary) `Ok(false)` for `v9.9.9`, and for `main` and `item/002-x` (branches, the second made with `git branch item/002-x`).
    - (boundary) A `GitCli` on a worktree added with `git worktree add <c.root>/wt -b wt`: `Ok(true)` for `ann`. A `GitCli` (same environment) on `<c.root>/empty`, an empty directory beside the project: `Err(Failed { what: "git show-ref", .. })`. The adapter sets `GIT_CEILING_DIRECTORIES` to that directory's parent (the locked `git_cli.rs` shows it), so git finds no repository above it.

### In `orq-cli` (`crates/orq-cli/tests/run_shipped_fix.rs`)

`prepare`, `invoke` and `expected` of the locked `run_red.rs` are copied, with the item file's text as a parameter of `prepare`. `fixed_item(extra)` = the fixture `item-002-rounds-and-sha.md` with `extra` inserted after its first line. `FIXED` = `fixed_item("Fixes release: v0.1.0\nReported at: 2026-12-08T10:00-03:00\n")`. After `prepare`, `c.git(&["tag", "v0.1.0"])` unless a case says otherwise. Criteria 15 and 16 keep `prepare`'s fake `shipcraft` unchanged.

15. A fix item through the RED (agent `codex`).
    - `orq run <project> 002`: exit 1 with the locked green refusal (`orq refused: the green session changed nothing (claude, exit 97)`); stdout is `expected("codex")` with its line `orq: shipcraft red: locked LOCK` replaced by `orq: CMD: locked LOCK`; `shipcraft.calls` is `status\nred\n--fix\n--reported-at\n2026-12-08T10:00-03:00\n--fixes-release\nv0.1.0\nstatus\n`; `codex.calls` holds `LINE(CMD)` followed by `\n`; the HEAD commit is `test: RED for item 002` and holds LOCK.
    - (boundary) A fresh case: `orq run <project> 002 --dry-run` exits 0, and its stdout holds `orq: lane behavior\norq: fixes a shipped release: CMD\norq: red: `.
16. Refusals before any session. Each: exit 1, stdout empty, `git branch --list item/*` empty, no `codex.calls` and no `claude.calls`, `shipcraft.calls` is `status\n`.
    - (a) No `git tag`: stderr is T1's three lines, each ending in `\n`.
    - (b) `prepare` with `fixed_item("Fixes release: v0.1.0\nReported at: 2026-02-30T10:00-03:00\n")`: stderr is `orq refused: item file PATH cannot be read\n`, `Why: ` and `D2(3, "2026-02-30T10:00-03:00")` and `\n`, `Next: fix the item file and run again\n`.
17. Shipcraft refuses after the session. This case only: after `prepare` (with `FIXED`) and the tag, `c.script("shipcraft", ..)` writes a new fake in place of `prepare`'s. It keeps `prepare`'s record line (appending to `shipcraft.calls`) and its `status)` branch; its `red)` branch prints `TAGERR` (criterion 13) to stderr and exits 2, writing no lock.
    - Exit 1. stdout is the first four lines of `expected("codex")`, each ending in `\n`. stderr is `orq refused: shipcraft red --fix failed\n`, `Why: exited with 2; stderr: ` and `TAGERR`'s three lines joined by single spaces and `\n`, then RECOVERY and `\n`.
    - BRANCH is checked out; `git rev-list --count main..HEAD` is `0`; `crates/demo/tests/red case.rs` is untracked; LOCK does not exist; `shipcraft.calls` is `status\nred\n--fix\n--reported-at\n2026-12-08T10:00-03:00\n--fixes-release\nv0.1.0\n`.

Which case is which rule's boundary (red.md's "two cases per rule"):
- criteria 1 to 6, 10, 11 and 12 to 14 carry their own;
- criterion 8's first part is criterion 7's other side (no handover); its control is the non-fix invariant (choice 8), also held by criteria 4 (`plain`), 5 (other kinds) and 6;
- criterion 9 (a) and (b) are the two sides of step 9b; criterion 9 (c) is step 16's error side;
- criteria 15 to 17 are the binary's side of criteria 7, 9 (a) with criterion 11, and 9 (c) with criterion 13.

### Locked cases the change could affect

None changes, and none is expected to fail:
- `phase_prompt.rs`, `pack.rs`, `repair_pack.rs`, `repair_pack_run.rs`, `fix_prompt.rs`: their specs have no shipped fix, so every prompt, pack text, prefix and version is the same.
- `dry_run.rs` and the CLI `run_dry_run.rs`: no shipped fix, so the plan text is the same.
- `run_red.rs` (core and CLI), `run_green.rs`, `run_journal.rs`, `run_pr*.rs`, `run_fix.rs`, `run_caps.rs`, `run_merge_wait*.rs`, `run_interrupt*.rs`, `run_repair*.rs`, `run_resume*.rs` and the other run tests: no shipped fix, so no `tag_exists` and no `red_fix` call, and the same `red` call, progress lines and journal rows. Their fakes implement neither new method; the default bodies are never reached.
- `item_files.rs`, `item_areas.rs`, `fences.rs`, `item_outside.rs`, `item_texts.rs`, `pack_files.rs`, `lock_areas*.rs`: their files have no `Fixes release:` or `Reported at:` header line. `item_areas.rs` criterion 10 loads every file in `docs/items`, this one included (Precondition).
- `shipcraft_cli.rs`, `shipcraft_redo.rs` and the other shipcraft adapter tests: `red` and `redo` are unchanged.
- `git_*.rs`: no existing method changes.
- `journal_files.rs`, `report.rs`, `status*.rs`: no journal key and no output change.
- `orq-arch`'s blueprint case: no crate or dependency is added.

## Expected size

17 new test cases (test functions) are planned, and no locked function is edited, so 17 count toward the cap of 24. A case is one `#[test]` function; a criterion's sub-cases run in it, each on fresh fakes or a fresh case folder. Budget per criterion, in functions:
- criteria 1 to 6: 1 each (6);
- criteria 7 to 9: 1 each (3);
- criteria 10, 11: 1 each (2);
- criteria 12, 13: 1 each (2);
- criterion 14: 1;
- criteria 15 to 17: 1 each (3).

Product code: about 500 to 650 lines predicted (the two value types and their parsers, the item file checks, `red_fix`, `tag_exists`, the RED step, the prompt, pack and plan lines), under the 1,000-line rule that splits an item before its RED.

That is 17. The RED may split criterion 9, 10, 11 or 15 into two functions each, up to 21, within the task's 24. If it cannot cover a criterion within 21, it stops before `shipcraft red` and reports. If this slice must shrink, criteria 17, 14 and 6 go first, in that order; criteria 2, 7, 10, 11, 12 and 16 stay.
