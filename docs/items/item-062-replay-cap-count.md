# Item 062: the replay cap refusal counts the journal's peak streak (0.2 Flow)

Area: replay

Fixes release: shipcraft-orchestrator-v0.2.0

A fix of shipped behavior, and escape E8. When the journal's fix rows reach a lower cap than the run that wrote them, item 020's replay cap refusal says "already count `<k>`" and "run orq run again with --ci-cap above `<k>`". Today `<k>` stops at this run's cap. So the person who follows that Next line can get a second replay cap refusal, and orq reads no status. spec-06 point 8 decides the rule: `<k>` is the journal's count, the peak streak of that reason over a replay with no cap, and the trigger does not change. This item makes the core count that way. It also records the defect in `docs/escapes/`, with its reproduction and its pre-fix sha, and amends item 020's Behavior step 1.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), approved the defect-prevention work with the escapes as its step 0, and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: `<k>` is the journal's count: the peak, over the rows the replay already reads, of that reason's count in a twin of the tracked item that has no cap (spec-06 point 8, the escape's option a). The texts of the refusal do not change; only the number in them does. spec-06 leaves no text for this item to freeze.
- choice 2: the trigger and its reason do not change. The refusal fires when the capped replay leaves the item `Waiting`, and the capped `rounds()` name the reason, CI first, as item 020 says. The twin only gives the number, never the reason. Criteria 6, 8 and 10 hold this; criterion 7 is a control for the streak reset.
- choice 3: the change stays in the core's crate-private code: `Fixes::replay` (`pr.rs` and `pr/journaled/resumable/fixes.rs`) and `Judge::found` (`pr.rs`). No public signature changes and no stub is needed. The crate-private change is frozen under Frozen interface. The tests reach the behavior through `run_with_fixes(...).with_caps(...)`, as item 020's do.
- choice 4: the tests run in the core with port fakes, not through the binary. This departs from spec-06's acceptance preamble ("fake `shipcraft`, `gh`, `codex` and `claude` and temporary git repositories"); Choices 6 says why. One new file, `crates/orq-core/tests/replay_cap_count.rs`, 11 cases.
- choice 5: the `Fixes release:` line names `shipcraft-orchestrator-v0.2.0` (fact 6). No `Reported at:` line: the escape notes give the recheck date (2026-12-09), not the time of the first report.
- choice 6: `Area: replay`. No other item names it (fact 7).
- choice 7: the escape record `docs/escapes/pr27-f74be279a81f-F1.md` and its row in `docs/escapes/README.md` go into the docs commit on main that adds this item file, before the RED, as item 055's choice 8 does. Not into the GREEN commit: the benchmark later reverts the fix, and the record must survive that revert. Item 056 put its record in the GREEN commit, and the GREEN left it out (dfec887 added it after the merge). The one-line amendment of item 020's Behavior step 1 describes the fixed code, so it goes into the GREEN commit (Behavior, Docs).
- choice 8: the twin is a struct literal of `Item` in `fixes.rs`, not a `pub(crate)` method on `Item` in `lib.rs` (Choices 5).
The file is `docs/items/item-062-replay-cap-count.md`, so the branch is `item/062-replay-cap-count`. Run it with plain `orq run` or a queue entry without `--draft`: the draft trial was reverted at faaf0a8.

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-01 ("Past the round cap, the item becomes waiting for a person"), spec-04 (three-line refusals), spec-06 (environment contract) point 8 and its criterion 9, which this item enforces. Item 015 (choice 13: the rounds rebuilt from the journal), item 016 (choice 1: only the newest row of each head counts), item 020 (choice 3, Behavior "The replay cap" steps 1 to 4, criterion 5, fact 16, Limits), item 040 (the `Fixes release:` line), item 023 (the `Area:` line), item 055 (choice 8: the record before the RED), item 056 (the escape item's shape and `docs/escapes/`), items 012, 013, 017 and 019 (structure). The escape record `pr27-f74be279a81f-F1`, the escapes README and the contract draft ("Outside the environment contract: the replay cap count"), all in the owner's notes. Code read at a39c229 and unchanged on main dfec887 (fact 1): `crates/orq-core/src/lib.rs` (`Item` and `Tracking` 46 to 57, `Item::tracked` 149, `Item::report` 164 to 202, `Item::rounds` 207, `after_failure` 223), `crates/orq-core/src/pr.rs` (`Fixes` 252, `Replayed` 284, `Judge::found` 404 to 470, the refusal texts 934 to 982), `crates/orq-core/src/pr/journaled/resumable/fixes.rs` (`replay` 65 to 112), `crates/orq-core/src/pr/journaled.rs` (`fixes` 532, `caps` 544), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - A run with `--ci-cap=3` can write two CI fix rows at two heads. A rerun with `--ci-cap=1` then refuses with `(1 failure in a row)`, `already count 1 for CI` and `Next: run orq run again with --ci-cap above 1`. Following that Next line with `--ci-cap=2` gives a second replay cap refusal, `already count 2`, and orq still reads no status. Only `--ci-cap=3` reads the statuses (fact 2).
  - Review has the same clamp.
  - The cause: the replayed failure that reaches the cap makes the item `Waiting`. `Item::report` then ignores every later replayed row, and the refusal prints the frozen `rounds()` count.
  - The defect passed RED, GREEN and review of PR #27 and was found later by a probe. Nothing records it in the repository.
- Success signal, in the core with the fakes of `run_with_limits.rs`:
  - two CI fix rows at two heads, `Caps { ci: 1, review: 2 }`: the refusal is item 020's replay cap refusal with `(2 failures in a row)`, `already count 2 for CI and this run's CI cap is 1` and `--ci-cap above 2`; no status is read;
  - the same rows at `Caps { ci: 3, review: 2 }` read the statuses once;
  - the same for review;
  - a CI streak of 2 that a later review row reset still gives `<k>` 2 at CI cap 1 (the peak, not the final count);
  - a review cap reached first still names review, with the review peak, even when the CI peak later passes the CI cap;
  - rows at the live head and rows before the last green start do not count;
  - `docs/escapes/pr27-f74be279a81f-F1.md` exists, with the reproduction, the pre-fix sha and no local path.
- Out of this item:
  - moving the trigger to the uncapped counts (the escape's sub-question; choice 2);
  - reading the statuses before the replay cap refusal (item 020's Limits);
  - a binary case (choice 4; Choices 6);
  - the other escapes (E1 to E7) and their records;
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED, the orchestrating session commits this file, `docs/escapes/pr27-f74be279a81f-F1.md` and this item's row of `docs/escapes/README.md` on main, in one docs commit (choice 7; Behavior, Docs). It then runs criterion 12's commands on that commit.
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.2.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: no public interface changes. The RED commit holds the new test file and the lock, `test: RED for item 062`. The RED uses exactly the file name and the eleven function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo test -p orq-core --test replay_cap_count` and sees exactly criteria 1, 3, 5, 6, 8, 10 and 11 fail and criteria 2, 4, 7 and 9 pass; then `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN changes `pr.rs` and `fixes.rs` (Behavior), amends item 020's one line (Behavior, Docs), runs `cargo fmt` and clippy, and makes one commit.
  - Before the merge, the orchestrating session runs criterion 13's commands.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain, in throwaway copies (`git archive`) of main and of a39c229 under the session's scratch folder, each with its own target folder, all deleted afterwards. Nothing ran in the real checkout. No real agent, `shipcraft` or `gh` ran: the core cases use the fakes of `run_with_limits.rs`.

1. From a39c229 to main dfec887, `crates/orq-core/src/pr.rs`, `pr/journaled.rs`, `pr/journaled/resumable/fixes.rs`, `tests/run_with_limits.rs` and `tests/replay_same_head.rs` are byte for byte the same. `lib.rs` changed only from line 386 on (item 052's card), so the state machine's lines hold. The line numbers below hold on both.
2. The record's reproduction (Behavior, Docs), exactly as written, run with a relative source path against the a39c229 copy, printed exactly the block under "Observed at the pre-fix sha", with nothing on stderr: at `--ci-cap=1` `(1 failure in a row)`, `already count 1`, `above 1`, no status read; at `--ci-cap=2` `(2 failures in a row)`, `already count 2`, `above 2`, no status read; at `--ci-cap=3` the ordinary CI cap refusal `(3 failures in a row)` after one `statuses:` call.
3. Root cause, by reading at a39c229:
   - `lib.rs` 182 to 185 with `after_failure` 223 to 229: the replayed CI failure that reaches the cap moves the item to `Waiting`. `Item::report` matches no arm in `Waiting` (`_ => return ignored`, 197), so later replayed rows change nothing, and `rounds()` stays at the cap.
   - `fixes.rs` 87 to 112: the replay loop keeps feeding rows into that item.
   - `pr.rs` 447 to 453: the replay cap path takes `count` from `tracked.rounds()`, although `Replayed::count` is documented at `pr.rs` 286 as "The journal's count for that reason".
   - `pr.rs` 955 to 979: the refusal prints that count as `(<k> …)`, `already count <k>` and `above <k>`.
   - Item 020 says two things: choice 3 and the Why text say "the journal's count"; Behavior step 1 (its line 160) says `rounds()`. spec-06 point 8 settles it for the journal's count.
4. A prototype of Behavior on a copy of main, never committed: the twin built as the struct literal under Behavior, `Fixes::replay` returning the peaks as `Rounds`, and `Judge::found` taking `<k>` from the peak (never below `rounds()`). After `cargo fmt`: 60 lines added and 22 removed in two files (`fixes.rs` +46 −16, `pr.rs` +14 −6). With it:
   - the reproduction printed exactly the block under "Expected";
   - `cargo fmt --check` and `cargo clippy -p orq-core --all-targets --locked -- -D warnings` passed;
   - every `orq-core` test passed (457, the 11 new ones among them), and the `orq-cli` tests `run_caps.rs`, `run_fix.rs`, `run_pr.rs` and `run_resume.rs` passed.
5. The test file of Acceptance criteria, written in full: on the a39c229 copy, criteria 1, 3, 5, 6, 8, 10 and 11 fail and criteria 2, 4, 7 and 9 pass; with the prototype, all 11 pass. Three wrong fixes on top of the prototype:
   - the reason picked from the peaks (CI when the CI peak reaches the CI cap): only criterion 10 fails;
   - the final uncapped count instead of the peak: criteria 6 and 8 fail;
   - a second counter over every fix start of the item, with no head and no green-start rule: criteria 9 and 11 fail.
   The file has 1594 lines after `cargo fmt`, of which 1321 are copied from `run_with_limits.rs`.
6. The tag. `git blame` at a39c229: `pr.rs` 447 to 463 (the replay cap path) and `Judge::replayed` (934 to 982) come from e4bc837, item 020 (#27, squashed). The replay loop in `fixes.rs` comes from 1121f4e (item 015) and 98f3481 (item 016). `git tag --contains <sha> --sort=v:refname` lists `shipcraft-orchestrator-v0.2.0` first for all three, and v0.1.0 contains none of them. So the defect shipped in v0.2.0, as the notes' table says.
7. `replay` is a valid area under item 023's rules (1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`, starting with a letter or digit), and no item file on main names it. With this file in a copy's `docs/items/`, `item_areas.rs`, `item_card.rs` and `item_shipped_fix.rs` pass. The other escape items name `signal` (055), `shipcraft` (056, merged at 36c5534), `argv` (057), `agent` (058), `run, branch` (059), `worktree` (060) and `base` (061). None plans to change `pr.rs` or `fixes.rs`: item 054 and the 055 and 056 drafts name them only to read them or their tests.
8. The locked replay cases keep their numbers. `two_rows` puts both fix rows at `H`, and item 016 keeps only the newest row of a head, so those journals hold one counted row per reason: peak and cap agree. Item 020's fact 16 holds: at caps 2 and 2, orq never writes the rows that make the replay alone reach a cap.
9. One journal with both reasons (criterion 8), at three cap settings: CI, CI, review, review at four heads. At `Caps { ci: 1, review: 1 }` the refusal is CI with `<k>` 2. At `Caps { ci: 3, review: 1 }` it is review with `<k>` 2: raising the named cap clears that reason, and the other reason's cap can still stop the replay. At `Caps { ci: 3, review: 3 }` orq reads the statuses.
10. The binary has no case for the replay cap refusal today: `git grep 'already count' main -- crates/orq-cli` prints nothing. `run_caps.rs` criterion 19 covers the live CI cap and a plain rerun, not the replay cap.

## Choices

1. `<k>` is the peak over a replay with no cap, not the final count and not a count of rows.
   - spec-06 point 8: "`<k>` is the journal's count: the peak streak of that reason over an uncapped replay of the journal."
   - With cap = peak + 1, the replay never reaches `Waiting` for that reason, so "above `<k>`" reads the statuses (criteria 2, 4 and 5).
   - The final count is wrong after a reset: CI, CI, then a review row gives a final CI count of 0, and "already count 0 … above 0" is false (criterion 6).
   - A count of rows is wrong across a reset: CI, review, CI is a streak of 1 (criterion 7). It also ignores item 016's rule that only the newest row of a head counts (criterion 9) and the rows the replay skips (criterion 11).
   - For review the peak equals the final count: the state machine never resets it.
2. The trigger and the reason stay (spec-06 point 8: "The trigger does not change"). The capped item decides whether the refusal fires and which reason it names, CI first. The reason comes from the capped `rounds()`, never from the peaks. Moving the trigger to the uncapped counts would let a journal whose CI streak a review reset go on at a lower cap: a behavior change beyond the message. Picking the reason from the peaks would name CI when review reached its cap first (criterion 10).
3. The twin is fed the same reports as the tracked item, from the same rows. So it follows items 015 and 016 by construction: rows since the last green start, the newest row of each head, rows at the live head skipped, a review row read as a CI pass then a Blocking review. A second counter with its own rules would drift; criteria 9 and 11 lock the row rules.
4. The peak is never below `rounds()`. `replay` runs once per run; a later call, or a run with no fix hook, returns the tracked item's counts. That keeps every path that does not replay exactly as today.
5. No public interface, and no change in `lib.rs`. `Fixes` and `Replayed` are crate-private, so the change is free behind `run_with_fixes`. The twin is a struct literal of `Item` in `fixes.rs`. It compiles there because a crate root's private fields are visible to its submodules. `Item::tracked(...)` would be wrong: a fresh tracked item is `Queued`, and `Item::report` ignores `Report::Head` in `Queued`, so the twin would count 0 and the clamp would hide it. A `pub(crate)` method on `Item` would put the twin next to the state machine, but it touches `lib.rs`, which items 054 and 059 change; the struct literal avoids that overlap, at the cost of tying the replay to `Item`'s private layout.
6. Core cases, no binary case. spec-06's criteria open with "fake `shipcraft`, `gh`, `codex` and `claude` and temporary git repositories". No orq-cli case covers the replay cap refusal today (fact 10). A binary case would need a new test file with a copy of `run_caps.rs`'s fake-tool setup, because `run_caps.rs` is locked by item 020. The binary prints the core's `Refusal` unchanged, so a core case with the journal written directly checks the same rule. This departs from spec-06's preamble, and the PR lists it as an owner's choice. The criteria name the rerun that reads the statuses (criteria 2, 4, 5, 7, 8, 9, 10 and 11), as spec-06 criterion 9 asks.
7. One record and one row, as item 056. The record id is `pr27-f74be279a81f-F1`. The records name the pre-fix sha a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08, where the notes rechecked it; the item branches from a later main where the code is the same (fact 1).
8. The repository is public. The record has no local path or user name. The reproduction makes its own folder with `mktemp -d`, takes the source tree as an argument, and its copy of the source comes from `git archive`, which leaves the reader's checkout and `.git` as they are.
9. The amendment of item 020 is one line, its Behavior step 1, in the GREEN commit. spec-06 asks for it. No other line of item 020 changes; its choice 3 and Why text already say "the journal's count".

## Behavior

### The replay (`Fixes::replay`, `fixes.rs`)

- The rows and their order do not change: the item's fix rows since its last green start, the newest row of each head, rows at the live head skipped, a review row reported as `Head`, a passed CI and a Blocking review, a CI row as `Head` and a failed CI.
- Before the loop, `replay` builds a twin as a struct literal of `Item`, with the tracked item's `lane` and `state`, and a `Tracking` with the tracked item's `head` and `rounds` and with `caps` set to `Caps { ci: u8::MAX, review: u8::MAX }`. Not `Item::tracked(...)`: a fresh tracked item is `Queued` and ignores every `Report::Head`.
- Each report goes to the tracked item, as today, and then to the twin.
- After each report, the peak of each reason is the larger of the peak so far and the twin's count for that reason (`ci_failures`, `review`). The peaks start at the tracked item's `rounds()`.
- `replay` returns the peaks as `Rounds`. When it does not replay (no fix hook, or already replayed in this run), it returns the tracked item's `rounds()`.

### The replay cap (`Judge::found`, `pr.rs`)

- `Judge::found` keeps the peaks: `let peaks = rows.fixes().map_or(tracked.rounds(), |fixes| fixes.replay(tracked, head));`.
- When the fix hook is present and the tracked item is `Waiting` right after the replay, the refusal fires as today: the reason is CI when `rounds().ci_failures >= caps.ci`, else review; `<cap>` is that reason's cap of this run. The peaks never pick the reason.
- `<k>` is that reason's peak (never below its `rounds()` count). It fills item 020's texts, which do not change:
  - `orq refused: item <id> reached its CI round cap on PR #<n> (<k> failures in a row)`, `1 failure` when `<k>` is 1;
  - `Why: the journal's fix rows already count <k> for CI and this run's CI cap is <cap>, so orq read no status at <h> and starts no fix session; the item waits for a person`;
  - `Next: run orq run again with --ci-cap above <k> (orq then reads the statuses at <h> and starts a fix round only if one fails), or …` as today;
  - and the review texts with `(<k> reviews with Blocking findings)`, `already count <k> for review`, `--review-cap above <k>`.
- So `<k>` can be above `<cap>`: `already count 2 for CI and this run's CI cap is 1`.
- The notice, the progress lines, the calls and the rows are as today. No status is read.

### Outcomes (the contract; live head `F1`, rows at other heads unless said)

| Fix rows, oldest first | Caps (ci, review) | Result |
|---|---|---|
| CI, CI | 1, 2 | replay cap, CI, `<k>` 2, cap 1 |
| CI, CI | 2, 2 | replay cap, CI, `<k>` 2, cap 2 (unchanged) |
| CI, CI | 3, 2 | one status read (unchanged) |
| review, review | 2, 1 | replay cap, review, `<k>` 2, cap 1 |
| CI, CI, CI | 1, 2 / 2, 2 / 3, 2 | replay cap, CI, `<k>` 3 |
| CI, CI, review | 1, 2 | replay cap, CI, `<k>` 2 (the peak) |
| CI, review, CI | 1, 2 | replay cap, CI, `<k>` 1 (unchanged) |
| CI, CI, review, review | 1, 1 / 3, 1 | CI `<k>` 2, then review `<k>` 2 |
| CI and CI at one head (item 016) | 1, 2 | replay cap, CI, `<k>` 1 (unchanged) |
| review, review, CI, CI | 1, 1 | replay cap, review, `<k>` 2 (review reached its cap first) |
| CI, CI, then a refused CI row at `F1` | 1, 2 | replay cap, CI, `<k>` 2 (the row at the live head does not count) |
| CI, a green start, then CI, CI | 1, 2 | replay cap, CI, `<k>` 2 (the row before the green start does not count) |

### Docs

In the docs commit on main before the RED (Status choice 7), by the orchestrating session:

1. `docs/escapes/pr27-f74be279a81f-F1.md`: exactly the text under "The escape record" below, between the outer four-backtick fences, without the fences.
2. `docs/escapes/README.md` (it exists on main since dfec887): this row added as the last row of its table. No other line changes, and `docs/README.md` does not change.

```text
| [pr27-f74be279a81f-F1](pr27-f74be279a81f-F1.md): the replay cap refusal's count is clamped to the run's cap | a39c229a5727 | f74be279a81f | f77bb62c33d6 | message | shipcraft-orchestrator-v0.2.0 | item 062 |
```

In the GREEN commit (mechanical):

3. In `docs/items/item-020-notify-timer.md`, the GREEN replaces this line (Behavior, "The replay cap", step 1):

```text
1. the reason is CI when `rounds().ci_failures >= caps.ci`, else review; `<k>` is that reason's count (`ci_failures` or `review`) and `<cap>` its cap;
```

with this line, and changes nothing else under `docs/`:

```text
1. the reason is CI when `rounds().ci_failures >= caps.ci`, else review; `<k>` is the journal's count for that reason: the peak of its count (`ci_failures` or `review`) while the same fix rows are replayed with no cap, never below `rounds()` (amended by item 062, spec-06 point 8); `<cap>` is that reason's cap;
```

#### The escape record

````markdown
# pr27-f74be279a81f-F1: the replay cap refusal's count is clamped to the run's cap

- Found by: a probe of PR #27 (item 020), at its head f74be279a81f (finding F1). It still reproduced at the PR's final head f77bb62c33d6.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.2.0 (PR #27, squashed as e4bc837).
- Fixed by: item 062 (`docs/items/item-062-replay-cap-count.md`).
- Severity: message. A misleading refusal costs one extra rerun. No data loss, no wrong state, no session spent.
- Class: MSG.

## Rule

spec-06, point 8: "In item 020's replay cap refusal, `<k>` is the journal's count: the peak streak of that reason over an uncapped replay of the journal." and "So the Next line's promise holds: `orq run` again with `--ci-cap` (or `--review-cap`) above `<k>` reads the statuses instead of refusing again." Item 020, choice 3: "returns a new refusal built from the journal's count".

## Reproduction

Make a copy of the source at the pre-fix sha: `T=$(mktemp -d) && git archive a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 | tar -x -C "$T"`. It needs a clone that has that commit; in a shallow clone, run `git fetch --unshallow` first. Your checkout and its `.git` stay as they are, and `rm -rf "$T"` removes the copy.

Then run this script with that folder's path, absolute or relative to the folder you run it from. The path must not contain `"` or `\`. The script builds a throwaway crate in its own folder (`mktemp -d`). The crate copies the fakes of `crates/orq-core/tests/run_with_limits.rs` and calls only the public `orq-core` API. The script copies `rust-toolchain.toml`, so the probe builds with the pinned toolchain; rustup installs it if it is missing. The probe crate depends only on orq-core, which has no dependencies, so the build needs no network; only installing the toolchain does. Set `CARGO_TARGET_DIR` to reuse a target folder. A build error shows on stderr and stops the script.

```sh
#!/bin/sh
# Repro for pr27-f74be279a81f-F1: the replay cap refusal's count is clamped to the run's cap.
# Usage: repro.sh <orq source tree at the sha to test>
# Builds a throwaway crate that reuses the fakes of crates/orq-core/tests/run_with_limits.rs
# (public orq-core API only: run_with_fixes(...).with_caps(...)) and replays one journal,
# two CI fix rows at two heads, at CI caps 1, 2 and 3.
set -e
WC=$(cd "${1:?usage: repro.sh <orq source tree>}" && pwd)
P=$(mktemp -d)
trap 'rm -rf "$P"' EXIT
mkdir -p "$P/tests/fixtures" "$P/src"
: > "$P/src/lib.rs"
cp "$WC/rust-toolchain.toml" "$P/"
cp "$WC"/crates/orq-core/tests/fixtures/* "$P/tests/fixtures/"
cp "$WC"/crates/orq-core/tests/run_with_limits.rs "$P/tests/probe.rs"
cat > "$P/Cargo.toml" <<TOML
[package]
name = "probe-core"
version = "0.0.0"
edition = "2024"
publish = false
[dependencies]
orq-core = { path = "$WC/crates/orq-core" }
[workspace]
TOML
cat >> "$P/tests/probe.rs" <<'RS'
// Two counted CI fix rows at distinct heads (H, then F2), as a run with --ci-cap=3 writes them.
fn two_ci_rows() -> Vec<JournalRow> {
    let mut rows = baseline_rows("002");
    rows.extend([
        fix_start("002", 1, 1, FixReason::Ci, H, true),
        fix_end("002", 1, 1, AttemptResult::Ok, Some(F2), None),
        fix_start("002", 2, 1, FixReason::Ci, F2, true),
        fix_end("002", 2, 1, AttemptResult::Ok, Some(F1), None),
    ]);
    rows
}
fn probe_run(cap: u8) {
    let f = replay_base(ci());
    let mut j = JournalFake::new(&f);
    set_rows(&mut j, two_ci_rows());
    let (r, _p) = limited(&j, &FixFake::new(&f), Some(Caps { ci: cap, review: 2 }), None, None);
    println!("== --ci-cap={cap}");
    match r {
        Ok(_) => println!("result: Ok"),
        Err(e) => println!("{e}"),
    }
    let reads = f.calls.borrow().iter().filter(|c| c.starts_with("statuses:")).count();
    println!("statuses calls: {reads}");
}
#[test]
fn probe_replay_count() {
    probe_run(1);
    probe_run(2);
    probe_run(3);
}
RS
cd "$P"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$P/target}"
cargo test -q --no-run --test probe
cargo test -q --test probe probe_replay_count -- --nocapture |
    grep -E '^(==|orq refused|Why|Next|statuses)'
```

## Observed at the pre-fix sha

The live head is `f…f` (40 `f`), and the two fix rows judged `b…b` and `e…e`.

```text
== --ci-cap=1
orq refused: item 002 reached its CI round cap on PR #13 (1 failure in a row)
Why: the journal's fix rows already count 1 for CI and this run's CI cap is 1, so orq read no status at ffffffffffffffffffffffffffffffffffffffff and starts no fix session; the item waits for a person
Next: run orq run again with --ci-cap above 1 (orq then reads the statuses at ffffffffffffffffffffffffffffffffffffffff and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at ffffffffffffffffffffffffffffffffffffffff yourself, fix any failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 0
== --ci-cap=2
orq refused: item 002 reached its CI round cap on PR #13 (2 failures in a row)
Why: the journal's fix rows already count 2 for CI and this run's CI cap is 2, so orq read no status at ffffffffffffffffffffffffffffffffffffffff and starts no fix session; the item waits for a person
Next: run orq run again with --ci-cap above 2 (orq then reads the statuses at ffffffffffffffffffffffffffffffffffffffff and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at ffffffffffffffffffffffffffffffffffffffff yourself, fix any failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 0
== --ci-cap=3
orq refused: item 002 reached its CI round cap on PR #13 (3 failures in a row)
Why: shipcraft/ci is failure at ffffffffffffffffffffffffffffffffffffffff: on this machine: shipcraft ci failed (exit code 1); orq starts no fix session past the cap, and the item waits for a person
Next: read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir) and fix the failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 1
```

At `--ci-cap=1` the Next line says "above 1", yet `--ci-cap=2` refuses again with no status read. Review has the same clamp: two review rows give "already count 1" at review cap 1.

## Expected

With the fix (item 062), the same script prints:

```text
== --ci-cap=1
orq refused: item 002 reached its CI round cap on PR #13 (2 failures in a row)
Why: the journal's fix rows already count 2 for CI and this run's CI cap is 1, so orq read no status at ffffffffffffffffffffffffffffffffffffffff and starts no fix session; the item waits for a person
Next: run orq run again with --ci-cap above 2 (orq then reads the statuses at ffffffffffffffffffffffffffffffffffffffff and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at ffffffffffffffffffffffffffffffffffffffff yourself, fix any failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 0
== --ci-cap=2
orq refused: item 002 reached its CI round cap on PR #13 (2 failures in a row)
Why: the journal's fix rows already count 2 for CI and this run's CI cap is 2, so orq read no status at ffffffffffffffffffffffffffffffffffffffff and starts no fix session; the item waits for a person
Next: run orq run again with --ci-cap above 2 (orq then reads the statuses at ffffffffffffffffffffffffffffffffffffffff and starts a fix round only if one fails), or check shipcraft/ci and shipcraft/review at ffffffffffffffffffffffffffffffffffffffff yourself, fix any failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 0
== --ci-cap=3
orq refused: item 002 reached its CI round cap on PR #13 (3 failures in a row)
Why: shipcraft/ci is failure at ffffffffffffffffffffffffffffffffffffffff: on this machine: shipcraft ci failed (exit code 1); orq starts no fix session past the cap, and the item waits for a person
Next: read Shipcraft's CI log (shipcraft/output/ci.log in this checkout's git dir) and fix the failure on item/002-rounds-and-sha as AGENTS.md says, then run shipcraft pr on item/002-rounds-and-sha and merge it yourself with shipcraft merge 13
statuses calls: 1
```

## Root cause

At the pre-fix sha:
- `crates/orq-core/src/lib.rs` 182 to 185, with `after_failure` 223 to 229: the replayed failure that reaches the cap moves the item to `Waiting`. `Item::report` ignores every report in `Waiting` (197), so the count stops at the cap.
- `crates/orq-core/src/pr/journaled/resumable/fixes.rs` 87 to 112: the replay keeps feeding rows into that item; the rows after the cap no longer count.
- `crates/orq-core/src/pr.rs` 447 to 453: the replay cap path takes its count from that frozen `tracked.rounds()`, although `Replayed::count` (286) is documented as the journal's count.
- `crates/orq-core/src/pr.rs` 955 to 979: the refusal prints it as "already count `<k>`" and "above `<k>`".

## Fix

`Fixes::replay` feeds the same reports to a twin of the tracked item with no cap (`u8::MAX`) and returns the peak count of each reason. `Judge::found` keeps its trigger and its reason (the capped item is `Waiting`, CI first, by the capped counts) and fills `<k>` with that reason's peak, never below `rounds()`. The peak, not the final count: a CI streak that a later review row reset still counts.

The test is `crates/orq-core/tests/replay_cap_count.rs`.

## Reverting for a benchmark

On a copy of the repository at the fix, restore `crates/orq-core/src/pr.rs` and `crates/orq-core/src/pr/journaled/resumable/fixes.rs` from the pre-fix sha (`git checkout a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 -- <the two files>`) and keep the test file. Then these seven tests fail: `ci_peak_above_this_runs_cap_is_the_count`, `review_peak_above_this_runs_cap_is_the_count`, `three_ci_rows_count_three_at_caps_one_to_three`, `the_count_is_the_peak_streak_not_the_final_one`, `both_reasons_past_their_caps_ci_first_then_review`, `a_review_cap_reached_first_names_review_even_when_the_ci_peak_passes_its_cap` and `rows_at_the_live_head_and_before_the_last_green_do_not_count`. These four are controls and still pass: `ci_count_equal_to_the_cap_and_a_cap_above_it`, `review_count_equal_to_the_cap_and_a_cap_above_it`, `a_review_between_ci_rows_breaks_the_streak` and `rows_at_one_head_count_once`. The reproduction above runs on the pre-fix sha itself and prints the observed text.
````

## Limits and open points for later items (not tested here)

- The Next line's promise holds per reason. When both reasons passed their caps, raising the named cap clears that reason, and the other reason's cap can then stop the replay with its own refusal (fact 9, criterion 8). That refusal names its own flag. Saying both caps in one refusal is a text change; a later item can do it if it matters.
- The replay cap refusal still reads no status, so it fires even on a PR that turned green (item 020's Limits). Unchanged.
- The twin's caps are `u8::MAX`, so the twin itself reaches `Waiting` only at a count of 255. Not reachable: a run writes a fix row only while the count stays below its cap, so the journal holds at most 254 counted rows of one reason in a row, even through `FixPorts::with_caps`.
- The twin is a struct literal, so it ties the journal replay to `Item`'s private fields. A later change to `Item` or `Tracking` must update it; the compiler flags that.
- `orq pending` and `orq status` do not show the replay cap count; they read no rounds. Unchanged.
- Files shared with other escape items under `orq queue` (items 055 to 061 may run beside this one):
  - `docs/escapes/README.md`: every escape item appends one row at the end of its table, but the drafts do it at different times. This item and the 055 draft append in a docs commit on main before the RED. The 057, 059, 060 and 061 drafts append in their GREEN commit. The 058 draft appends after its merge. So when this item's docs commit lands on main while a 057, 059, 060 or 061 GREEN branch is open, that branch's PR conflicts on the table's last line after its lock closed. A rebase fixes it but rewrites the RED and GREEN commits, and orq runs no rebase of its own. To avoid it, the orchestrating session commits this item's docs when no such GREEN branch is open, or one convention is chosen for every escape item (open point for the owner).
  - `docs/items/item-020-notify-timer.md`: only this item changes it.
  - No product file: no other escape item plans to change `pr.rs` or `fixes.rs`, and this item does not touch `lib.rs`, which items 054 and 059 change.
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. The change is a pure computation over journal rows inside the core, with no outside system, and the core cases run it with the fakes `run_with_limits.rs` already uses.

## Frozen interface

Nothing is added or changed in a public signature. The tests call these existing items, exactly as on main:

```rust
// orq-core (crates/orq-core/src/lib.rs and its modules), unchanged
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    pub ci: u8,
    pub review: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounds {
    pub ci_failures: u8,
    pub review: u8,
}
pub fn run_with_fixes(
    project: &str,
    item: &str,
    base: &str,
    timeout: Duration,
    poll: Duration,
    ports: &FixPorts<'_>,
    progress: &mut dyn FnMut(&str),
) -> Result<ItemRun, Refusal>;
impl<'a> FixPorts<'a> {
    pub fn with_caps(mut self, caps: Caps) -> Self;
    pub fn with_notifier(mut self, notifier: &'a dyn Notifier) -> Self;
}
impl AttemptStart {
    pub fn with_fix(mut self, reason: FixReason, head: Sha) -> AttemptStart;
}
impl AttemptEnd {
    pub fn with_fix_commit(mut self, commit: Sha) -> AttemptEnd;
}
```

The one crate-private change, in `crates/orq-core/src/pr.rs` (no test calls it; the GREEN writes it):

```rust
pub(crate) trait Fixes {
    /// Once per run, right before the PR stage's first judgement: … replayed into `tracked`,
    /// except the rows at `head`. Returns the peak count of each reason over the same rows
    /// replayed with no cap, never below `tracked.rounds()`; the tracked item's `rounds()` when
    /// it does not replay.
    fn replay(&mut self, tracked: &mut Item, head: Sha) -> Rounds;
    // ci_record and round unchanged
}
```

The refusal texts are item 020's, unchanged; only `<k>` changes.

## Acceptance criteria (countable)

Criteria 1 to 11 are each one `#[test]` function, with the name given. Criteria 12 and 13 have no test: the RED writes no test that reads `docs/`; the orchestrating session runs their commands. "Fails at the base" marks a case that must fail before the GREEN (measured on a39c229, fact 5); "control" marks a case that passes before and after.

### In `orq-core` (`crates/orq-core/tests/replay_cap_count.rs`)

A new file. It starts with the lines of the locked `crates/orq-core/tests/run_with_limits.rs` from its first line up to the line before its first `#[test]` (lines 1 to 1321), copied unchanged, except that the first line's comment reads `// Helpers copied unchanged from run_with_limits.rs (item 062).` (the `#![allow(dead_code)]` attribute stays). So it has `replay_base`, `two_rows`, `baseline_rows`, `fix_start`, `fix_end`, `s`, `e`, `claude`, `replay_progress`, `limited`, `capped`, `replayed`, `NotifyFake`, `nt`, `no_calls_starting`, `set_rows`, `ci`, `review`, `good`, the constants `H`, `F1`, `F2`, `CI_DESC` and the rest. No fixture is added. Write `FixReason::Ci` and `FixReason::Review` in full; add no `use` line beyond the copied ones. After the copy it adds:
- `const N2: &str = "dddddddddddddddddddddddddddddddddddddddd";` and `const N3: &str = "9999999999999999999999999999999999999999";`, two more heads.
- `fix_rows(rows: &[(FixReason, &str, &str)]) -> Vec<JournalRow>`: `baseline_rows("002")`, then for the `i`th tuple `(reason, judged, commit)`, counting from 1, `fix_start("002", i, 1, reason, judged, true)` and `fix_end("002", i, 1, AttemptResult::Ok, Some(commit), None)`.
- `cc()` = `fix_rows(&[(FixReason::Ci, H, F2), (FixReason::Ci, F2, F1)])` and `rr()` = `fix_rows(&[(FixReason::Review, H, F2), (FixReason::Review, F2, F1)])`.
- `replay_at(rows, statuses, caps) -> (Result<ItemRun, Refusal>, Vec<String>, Vec<String>, usize)`: `f = replay_base(statuses)`, a `JournalFake` on `f` with `set_rows(rows)`, then `limited(&j, &FixFake::new(&f), Some(caps), None, None)`; it returns the result, the progress, `f.calls()` and the number of rows appended (`j.rows.borrow().len()`).
- `statuses_reads(calls)`: how many calls start with `statuses:`.
- More private helpers are fine (a type alias for `replay_at`'s result, a helper that asserts a refusal and its status reads), as long as each criterion asserts what it says.

In every case the live head is `F1`. `replayed(reason, k, cap, F1)` is the copied helper: item 020's replay cap refusal with `<k>` and `<cap>` filled in. `capped(reason, n, F1)` is the copied ordinary cap refusal with `n` in it. "0 status reads" always comes with "0 rows appended".

1. `ci_peak_above_this_runs_cap_is_the_count`. `replay_base(ci())`, the rows `cc()`, `Caps { ci: 1, review: 2 }` and a `NotifyFake`, through `limited`: the result is exactly `replayed(FixReason::Ci, 2, 1, F1)` (first line `orq refused: item 002 reached its CI round cap on PR #13 (2 failures in a row)`, Why `the journal's fix rows already count 2 for CI and this run's CI cap is 1, …`, Next `run orq run again with --ci-cap above 2 …`); the progress is exactly `replay_progress()` then `orq: notified: ci-cap`; no call starts with `statuses:`; `f.count("run")` is 0; no row was appended; the notifier got exactly `[nt(NoticeKind::CiCap, "002", F1)]`; `j.released()` holds. Fails at the base (it gives `replayed(FixReason::Ci, 1, 1, F1)`).
2. `ci_count_equal_to_the_cap_and_a_cap_above_it` (control, boundary of 1). `replay_at(cc(), ci(), Caps { ci: 2, review: 2 })`: the result is exactly `replayed(FixReason::Ci, 2, 2, F1)`, the progress exactly `replay_progress()`, 0 status reads and 0 rows appended. Then `replay_at(cc(), ci(), Caps { ci: 3, review: 2 })` (the cap above `<k>`): the result is exactly `capped(FixReason::Ci, 3, F1)`, the progress is exactly `replay_progress()` then `orq: ci failed at <F1>: <CI_DESC> (round 3 of 3)`, and the calls hold `statuses:<F1>` exactly once.
3. `review_peak_above_this_runs_cap_is_the_count`. `replay_at(rr(), good(), Caps { ci: 2, review: 1 })`: the result is exactly `replayed(FixReason::Review, 2, 1, F1)` (first line ends `(2 reviews with Blocking findings)`, Next starts `run orq run again with --review-cap above 2`), although the queued statuses are green; the progress is exactly `replay_progress()`; 0 status reads; 0 rows appended. Fails at the base.
4. `review_count_equal_to_the_cap_and_a_cap_above_it` (control, boundary of 3). `replay_at(rr(), good(), Caps { ci: 2, review: 2 })`: exactly `replayed(FixReason::Review, 2, 2, F1)` and 0 status reads. Then `replay_at(rr(), review(), Caps { ci: 2, review: 3 })`: exactly `capped(FixReason::Review, 3, F1)` and 1 status read.
5. `three_ci_rows_count_three_at_caps_one_to_three` (boundary of 1: `<k>` two above the cap). The rows `fix_rows(&[(FixReason::Ci, H, F2), (FixReason::Ci, F2, N2), (FixReason::Ci, N2, F1)])` with `ci()`. For each cap 1, 2 and 3 (`Caps { ci: cap, review: 2 }`): exactly `replayed(FixReason::Ci, 3, cap, F1)` and 0 status reads. With `Caps { ci: 4, review: 2 }`: exactly `capped(FixReason::Ci, 4, F1)` and 1 status read. Fails at the base (caps 1 and 2).
6. `the_count_is_the_peak_streak_not_the_final_one` (boundary of 1). The rows `fix_rows(&[(FixReason::Ci, H, F2), (FixReason::Ci, F2, N2), (FixReason::Review, N2, F1)])` with `ci()` and `Caps { ci: 1, review: 2 }`: exactly `replayed(FixReason::Ci, 2, 1, F1)`, 0 status reads and 0 rows appended. The review row resets the CI streak to 0, so a final count would print 0, and a trigger moved to the final counts would read the statuses. Fails at the base (it gives 1).
7. `a_review_between_ci_rows_breaks_the_streak` (control). The rows `fix_rows(&[(FixReason::Ci, H, F2), (FixReason::Review, F2, N2), (FixReason::Ci, N2, F1)])` with `ci()`. `Caps { ci: 1, review: 2 }`: exactly `replayed(FixReason::Ci, 1, 1, F1)` and 0 status reads (a count of CI rows would print 2). `Caps { ci: 2, review: 2 }` (above `<k>`): exactly `capped(FixReason::Ci, 2, F1)` and 1 status read.
8. `both_reasons_past_their_caps_ci_first_then_review` (boundary of 1 and 3). The rows `fix_rows(&[(FixReason::Ci, H, F2), (FixReason::Ci, F2, N2), (FixReason::Review, N2, N3), (FixReason::Review, N3, F1)])` with `review()`. `Caps { ci: 1, review: 1 }`: exactly `replayed(FixReason::Ci, 2, 1, F1)` and 0 status reads (CI first). `Caps { ci: 3, review: 1 }`: exactly `replayed(FixReason::Review, 2, 1, F1)` and 0 status reads. `Caps { ci: 3, review: 3 }`: exactly `capped(FixReason::Review, 3, F1)` and 1 status read. Fails at the base (it gives `<k>` 1 for both).
9. `rows_at_one_head_count_once` (control, item 016 choice 1). The rows `two_rows(FixReason::Ci, FixReason::Ci)` (two CI rows at `H`) with `ci()`. `Caps { ci: 1, review: 2 }`: exactly `replayed(FixReason::Ci, 1, 1, F1)` and 0 status reads. `Caps { ci: 2, review: 2 }`: exactly `capped(FixReason::Ci, 2, F1)` and 1 status read.
10. `a_review_cap_reached_first_names_review_even_when_the_ci_peak_passes_its_cap` (boundary of 1: the reason). The rows `fix_rows(&[(FixReason::Review, H, F2), (FixReason::Review, F2, N2), (FixReason::Ci, N2, N3), (FixReason::Ci, N3, F1)])` with `review()`. `Caps { ci: 1, review: 1 }`: exactly `replayed(FixReason::Review, 2, 1, F1)` and 0 status reads. Review reached its cap first in the replay, so the reason is review even though the CI peak 2 is also above the CI cap; a reason picked from the peaks would give `replayed(FixReason::Ci, 2, 1, F1)`. `Caps { ci: 3, review: 3 }`: exactly `capped(FixReason::Review, 3, F1)` and 1 status read. Fails at the base (it gives `<k>` 1).
11. `rows_at_the_live_head_and_before_the_last_green_do_not_count` (boundary of 1: the rows). Two journals, each with `ci()`:
    - (a) `cc()`, then `fix_start("002", 3, 1, FixReason::Ci, F1, true)` and `fix_end("002", 3, 1, AttemptResult::Refused, None, None)` (a third CI row judged at the live head);
    - (b) `baseline_rows("002")`, then `fix_start("002", 1, 1, FixReason::Ci, N2, true)`, `fix_end("002", 1, 1, AttemptResult::Ok, Some(N3), None)`, `s("002", Phase::Green, 2, &claude(), 1)`, `e("002", Phase::Green, 2, 1, AttemptResult::Ok, None)`, `fix_start("002", 2, 1, FixReason::Ci, H, true)`, `fix_end("002", 2, 1, AttemptResult::Ok, Some(F2), None)`, `fix_start("002", 3, 1, FixReason::Ci, F2, true)` and `fix_end("002", 3, 1, AttemptResult::Ok, Some(F1), None)` (one CI row before a later green start).
    For each journal: `Caps { ci: 1, review: 2 }` gives exactly `replayed(FixReason::Ci, 2, 1, F1)` and 0 status reads; `Caps { ci: 3, review: 2 }` gives exactly `capped(FixReason::Ci, 3, F1)` and 1 status read. A counter over every fix row of the item would print 3. Fails at the base (it gives `<k>` 1).

### Docs (no test; the orchestrating session checks them)

12. Before the RED, on the docs commit that adds this file (choice 7):
    - `test -f docs/escapes/pr27-f74be279a81f-F1.md` succeeds, and the file equals, byte for byte (`diff`), the block under Behavior's "The escape record": the lines inside the four-backtick fence, without the fences.
    - `grep -c '^| \[pr27-f74be279a81f-F1\](pr27-f74be279a81f-F1.md): ' docs/escapes/README.md` prints 1, that line equals the row under Behavior's Docs, item 2, and it is the table's last line.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr27-f74be279a81f-F1.md` prints nothing.

    A mismatch is fixed in that docs commit before the RED starts.
13. Before the merge, on the PR's head:
    - `grep -c 'amended by item 062, spec-06 point 8' docs/items/item-020-notify-timer.md` prints 1, and ``grep -c "\`<k>\` is that reason's count" docs/items/item-020-notify-timer.md`` prints 0. A mismatch here does not reopen the GREEN (it makes one commit): the orchestrating session fixes it on main after the merge as a docs-only commit (AGENTS.md's mechanical lane), and the PR notes it.
    - `git diff --name-only <base>...HEAD -- crates/` lists exactly `crates/orq-core/src/pr.rs`, `crates/orq-core/src/pr/journaled/resumable/fixes.rs` and `crates/orq-core/tests/replay_cap_count.rs`. A mismatch here blocks the merge and is reported as a GREEN defect.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 4 and 8):
- `crates/orq-core/tests/run_with_limits.rs`, item 020 criterion 5: `replay_at_lower_ci_cap_notifies_without_reading_status` (`replayed(Ci, 1, 1, F1)`) and `replay_at_lower_review_cap_refuses_even_with_green_statuses_queued` (`replayed(Review, 1, 1, F1)`). Both use `two_rows`, one counted row per reason, so the peak is 1. Also criterion 4 (`higher_cap_resumes_next_fix_and_sets_its_prompt_cap`) and 6 (d) (`resumed_wait_notifies_with_the_live_head_and_item`), which replay without reaching a cap.
- `crates/orq-core/tests/replay_same_head.rs` (item 016, `newest_ci_at_same_head_keeps_ci_cap` and the rest), `run_with_fixes.rs` criterion 14 and `run_with_packs.rs`: at caps 2 and 2 the replay alone never reaches a cap (item 020 fact 16), so the replay cap path does not run; the replay's reports to the tracked item do not change.
- `crates/orq-cli/tests/run_caps.rs` (item 020 criterion 19), `run_fix.rs`, `run_pr.rs` and `run_resume.rs`: passed with the prototype.
- `crates/orq-adapter-item-files/tests/item_areas.rs`, `item_card.rs` and `item_shipped_fix.rs` load every `docs/items/*.md`, this file among them: its `Area:` line names one valid area, its `Fixes release:` line a well-formed tag, and its card has a Problem, a Success signal and numbered criteria (fact 7).
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"):
- "`<k>` is the journal's peak for CI": criterion 1 is the ordinary case, 5 and 6 are boundaries, and 2 is the control at and above the count.
- The same rule for review: criterion 3, with 4 as its control.
- "The trigger and its reason do not change": criteria 6, 8 and 10; criterion 7 is a control for the streak reset.
- "The twin reads the same rows as the replay": criterion 11, with 9 as the control for item 016's same-head rule.

## Expected size

11 new test cases (criteria 1 to 11, one function each), at most 12. No locked case changes. Seven fail at the base (criteria 1, 3, 5, 6, 8, 10 and 11); four are controls (2, 4, 7 and 9).

Lines, predicted per criterion (measured on the prototype and the written test file, fact 5):
- copied helpers (all criteria): 1321 lines, unchanged.
- new helpers (`N2`, `N3`, `fix_rows`, `cc`, `rr`, `replay_at`, `statuses_reads`): about 45 test lines.
- criterion 1: about 30 test lines; criteria 2 to 9: about 10 to 25 test lines each; criterion 10: about 25; criterion 11: about 45.
- product (all criteria): about 82 changed lines, `fixes.rs` +46 −16 and `pr.rs` +14 −6; at 1.44x, about 118.
- criterion 12: about 150 lines in the record and 1 row in `docs/escapes/README.md`, in the docs commit before the RED.
- criterion 13: 1 changed line in item 020, in the GREEN commit.

About 1,850 lines in all, of which about 82 are product lines (118 at 1.44x), far under the 1,000-line split rule, which counts product lines. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
