# Item 056: a file named as the project is refused as not a Shipcraft project (0.2 Flow)

Area: shipcraft

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and the first recorded escape. When the project argument of `orq run` names a regular file, orq says `.shipcraft.toml failed` and tells the person to fix a file that cannot exist. Item 003 already decides the message: a project uses Shipcraft when `<project>/.shipcraft.toml` exists, and when it does not, orq refuses the project as not a Shipcraft project. This item makes `ShipcraftCli::roles` follow that rule. It also adds `docs/escapes/`, a record of the defect with its reproduction and its pre-fix sha, so the fix can later be reverted on a copy to score review and test methods against a real defect.

Status: draft by Claude for the RED. Victor approved the defect-prevention work on 2026-12-09, with this escape as its step 0 (fix the escape and record it), and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the message is item 003's not-a-Shipcraft refusal (option A of the contract's point 7). `roles()` maps `ErrorKind::NotADirectory` to `Ok(None)`, as it maps `NotFound`. No new refusal, no new text, no change in the core. This is the confirmation spec-06 asks item 056 to give before its RED (Choices 1 says why, and that the contract draft's own condition points to B).
- choice 2: a read of `<project>/.shipcraft.toml` that fails with "not a directory" counts as "no such file". That covers a file, a symlink to a file, a path below a file, and a `.shipcraft.toml` symlink whose target runs through a file. Every other read error (a folder named `.shipcraft.toml`, a symlink loop, no permission, bad TOML) stays `.shipcraft.toml failed`.
- choice 3: the record is one file under one id, `docs/escapes/pr8-ce87472bf484-F3.md`. The second probe finding, `pr8-65711026657a-F2`, is the same defect with the item path as the project; the record names it and holds its reproduction too. `docs/escapes/README.md` gets one table row. One defect is one benchmark entry.
- choice 4: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`. `roles()` and its `NotFound` arm come from b1cdc6c (#8, `git blame` on lines 145 to 157), and the first tag that contains b1cdc6c is `shipcraft-orchestrator-v0.1.0` (`git tag --contains b1cdc6c`). No `Reported at:` line: the probe reports and the notes give the recheck date (2026-12-09) but no time of first report.
- choice 5: the area is `shipcraft` only. The product change is one arm in `crates/orq-adapter-shipcraft/src/lib.rs`. Areas lock against concurrent edits of shared files; the CLI test is a new file and the docs are a new folder plus one table row, so no in-flight item shares a file with this one. Item 040 added `cli` for a test file; this item does not. Item 052's change to `main.rs` applies only with `--queue` (checked on its branch), so the CLI test does not depend on it.
- choice 6: the docs (`docs/escapes/` and one row of the folder table in `docs/README.md`) are written by the GREEN, in its one commit, from the exact text under Behavior, as items 042 and 045 did. No test reads them; criterion 11 is a check with exact commands that the orchestrating session runs before the merge.
- choice 7: `--draft` with a file as the project is left as it is (Limits). One escape is one revertible benchmark fix: reverting this item's change must bring back exactly `pr8-ce87472bf484-F3`. `draft_allowed` (v0.24.0) is a different defect with no escape record.
The file is `docs/items/item-056-file-as-project.md`, so the branch is `item/056-file-as-project`. Run it with plain `orq run` (or a queue entry without `--draft`): the draft trial was reverted at faaf0a8.

Sources. AGENTS.md (the `--fix` rule; format and lint), docs/README.md (the folder table), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), docs/roadmap.md (0.1 "Stop and report on any Shipcraft refusal, verbatim"), spec-04 (exit codes; refusals are three lines), spec-06 (environment contract): point 7 and its criterion 8, which this item enforces, and point 6 (the closed list of path outcomes); spec-06 is written but not yet on main, so its citation holds once it lands. Item 003 (decision 3; Behavior step 1 and the refusal list; criteria 16 and 23), item 040 (the `Fixes release:` line and its tag check), item 023 (the `Area:` line), items 020, 042 and 045 (structure; docs in the GREEN commit). The escape records `pr8-ce87472bf484-F3` and `pr8-65711026657a-F2`, the escapes README and the contract draft's points 6 and 7, all in the notes repository, and their probe evidence. Code read at a39c229 and unchanged on main after item 053: `crates/orq-adapter-shipcraft/src/lib.rs` (`roles` 145 to 157, `status` 160, `ShipcraftBriefs::brief` 208, `ShipcraftReport::delivery` 902, `draft_allowed` 1087), `crates/orq-core/src/lib.rs` (`ShipcraftRead` 373, `tool_refusal` 510, `item_refusal` 545, `dry_run` 564 to 600), `crates/orq-core/src/worktree.rs` (`run_in_worktree` 152), `crates/orq-adapter-item-files/src/lib.rs` (`find` 24), `crates/orq-cli/src/main.rs` (`draft_refusal` 771 and `run` 792 on main; 769 and 790 at a39c229), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - `orq run <file> <item>` and `orq run <file> <item> --dry-run` refuse with `orq refused: .shipcraft.toml failed`, `Why: cannot read <file>/.shipcraft.toml: Not a directory (os error 20)` and `Next: fix .shipcraft.toml and run again`. The Next line cannot be followed: there is no such file.
  - The likely cause on the user's side is a swapped item and project (`orq run docs/items/item-002-….md 002`). A missing path and an empty folder already get the right refusal, so the person sees two different stories for one mistake.
  - The defect passed RED, GREEN and review of PR #8 and was found later by a probe. Nothing records it in the repository, so it cannot serve as a benchmark.
- Success signal, with a fake `shipcraft` that records its arguments:
  - `orq run <tmp>/afile 002 --dry-run`, where `afile` is a regular file, exits 1 with exactly `orq refused: <tmp>/afile does not use Shipcraft (no .shipcraft.toml)`, `Why: orq runs items only in projects that use Shipcraft` and ``Next: run `shipcraft init` in the project, or name a project that uses Shipcraft``, and the fake never ran.
  - The same without `--dry-run`, and with the item file's path as the project. Not with `--worktree` or `--draft`, which refuse earlier (Limits).
  - A project whose `.shipcraft.toml` is a folder, or a symlink to itself, still gives `orq refused: .shipcraft.toml failed`.
  - `docs/escapes/pr8-ce87472bf484-F3.md` and `docs/escapes/README.md` exist, with the reproduction, the pre-fix sha and no local path.
- Out of this item:
  - a distinct "is not a directory" refusal (option B of point 7);
  - `--draft`, `--worktree` and `orq report` with a file as the project (Limits);
  - the other escapes (E1, E3 to E8) and their records;
  - the notes repository's table (the orchestrating session updates it after the merge).
- Process:
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the interface exists and does not change. The RED commit holds the two new test files and the lock, `test: RED for item 056`. The RED uses exactly the two file names and the ten function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED writes no test that reads `docs/`.
  - The GREEN changes one arm of `roles()`, written exactly as fact 4 shows (the record quotes it), writes the two files under `docs/escapes/` and the `escapes/` row in `docs/README.md`, runs `cargo fmt` and clippy, and makes one commit.
  - Before the merge, the orchestrating session runs criterion 11's commands.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1, with a fake `shipcraft` (and fake `git`, `gh`, `codex` and `claude` that append their name to a file) on `PATH`, in throwaway folders under the session's scratch folder, deleted afterwards. orq was built from a `git archive` copy of a39c229 into a separate target folder. The fixed build was the same copy with choice 1's arm, after `cargo fmt`. Nothing ran in the real checkout. No real agent, no real `shipcraft` and no real `gh` ran.

1. At a39c229 the two repros reproduce. `orq run afile 009 --dry-run` and `orq run afile 009` (no `--dry-run`) both print `orq refused: .shipcraft.toml failed`, `Why: cannot read afile/.shipcraft.toml: Not a directory (os error 20)`, `Next: fix .shipcraft.toml and run again`, exit 1. The fake `shipcraft` never ran, and no file or folder was created next to `afile`.
2. The same refusal, with the path as typed, for `alink` (a symlink to `afile`), `afile/sub` and `afile/`.
3. Controls at a39c229: `nodir` (missing), `emptydir` (an empty folder) and `dang` (a folder whose `.shipcraft.toml` is a dangling symlink) each give `orq refused: <arg> does not use Shipcraft (no .shipcraft.toml)`, with the Why and Next lines above. A folder whose `.shipcraft.toml` is a folder gives `.shipcraft.toml failed` with `Is a directory (os error 21)`. A folder `loopy` whose `.shipcraft.toml` is a symlink to itself gives `.shipcraft.toml failed` with `Why: cannot read loopy/.shipcraft.toml: Too many levels of symbolic links (os error 62)` (os error 40 on Linux). An unreadable `.shipcraft.toml` (mode 000, not root) gives `.shipcraft.toml failed` with `Permission denied (os error 13)`.
4. With choice 1's arm, after `cargo fmt`:
   ```rust
   Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
       return Ok(None);
   }
   ```
   `afile` with and without `--dry-run`, `alink`, `afile/sub`, `afile/` and `viafile` (a folder whose `.shipcraft.toml` is a symlink to `../afile/x`) give the not-a-Shipcraft refusal with the argument as typed (`afile/ does not use Shipcraft …`). The controls rerun on the fixed build are unchanged: `nodir`, the folder named `.shipcraft.toml`, `loopy` and the mode-000 file. `emptydir` and `dang` were not rerun; they never reach the new arm (`NotFound`).
5. With the same arm, every test of `orq-adapter-shipcraft`, `orq-cli` and `orq-core` passes at a39c229 (`cargo test --no-fail-fast`), the locked `shipcraft_cli.rs` (9 cases), `run_dry_run.rs` (5) and `short_flags.rs` (2) among them. In a first run with three crates in parallel, two `run_fix.rs` cases hit their 15 s exit deadline under load; they passed alone and in the full rerun. `ErrorKind::NotADirectory` compiles on 1.99.1.
6. Only `dry_run` calls `ShipcraftRead::roles` in product code (`crates/orq-core/src/lib.rs` 570). `dry_run` is shared by `orq run --dry-run`, `orq run` and the PR paths (`lib.rs` 1310 and 1921, `pr.rs` 595, `pr/item.rs` 132, `pr/journaled.rs` 69), so they get the fix. `locked` calls `dry_run` before any git step, run lock or journal write. Without `--dry-run`, the `--draft`, `--queue` and `--notify` checks run first, and only when those flags are given.
7. `orq run afile 002` without `--dry-run`, with `PATH` set to `<root>/bin:/usr/bin:/bin`, fakes `git`, `gh`, `codex`, `claude` and `shipcraft` in `<root>/bin`, and `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` and `ORQ_SESSION` removed from the environment: at a39c229 it prints the three lines of fact 1; on the fixed build, the three lines of the not-a-Shipcraft refusal for `afile`, exit 1. In both, no fake ran and the folder holding `afile` has the same entries before and after.
8. `orq run afile 002 --worktree` refuses before `dry_run`, at a39c229 and on the fixed build: `run_in_worktree` loads the item first (`worktree.rs` 152), and `ItemFiles::find` (`item-files` `lib.rs` 24) maps only `NotFound`, so the read of `afile/docs/items` fails with `ENOTDIR`. The person sees `orq refused: item file docs/items cannot be read`, `Why: Not a directory (os error 20)`, `Next: fix the item file and run again`.
9. `orq run afile 002 --draft` refuses before `dry_run`: `orq refused: --draft needs Shipcraft's [roles] green_start = "beside-red" in afile`, `Why: cannot read .shipcraft.toml: Not a directory (os error 20)`. `draft_allowed` maps only `NotFound` to `Ok(false)` (`lib.rs` 1090). It came with item 049a (5ba2a13), first in `shipcraft-orchestrator-v0.24.0`. `draft_refusal` is the same on main.
10. `orq report afile` at a39c229 refuses at git, before `ShipcraftReport::delivery`: `orq refused: git rev-parse failed`, `Why: cannot run git: Not a directory (os error 20)`, `Next: give orq report the top folder of a git checkout, then run it again`. That Next line can be followed.
11. The record's reproduction script, exactly as written under Behavior, run from the scratch folder with a relative binary path (`sh repro.sh orq-prefix`) against the a39c229 build, printed exactly the block under "Observed at the pre-fix sha". Against the fixed build it printed the not-a-Shipcraft refusal for F3 and F2 and the same control.
12. No locked test asserts the "not a directory" text of `roles()`. The `Not a directory` texts in `journal_files.rs`, `shipcraft_check.rs`, `shipcraft_red_fix.rs` and `run_journaled.rs` are other reads (the journal, `check`, `red`, the run lock).
13. The tag exists in the clone: `git tag --contains b1cdc6c` lists `shipcraft-orchestrator-v0.1.0` first. b1cdc6c has one parent: PR #8 was squashed. `shipcraft` is a valid area name under item 023's rules (1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`). From a39c229 to main after item 053, no commit touches `roles()`, `dry_run`, `run_in_worktree` or `draft_refusal`.

## Choices

1. Option A of point 7, not a new "not a directory" refusal.
   - Item 003's decision 3 reads: "A project uses Shipcraft when `<project>/.shipcraft.toml` exists." No file can exist below a regular file, so the rule already gives the answer. Behavior step 1 says the same: "No such file: refused as not a Shipcraft project".
   - A missing path already gets this refusal (fact 3), so a file and a missing path now agree.
   - Option B needs a new refusal, a spec line and a check before `roles()`.
   - spec-06 adopts point 6's closed path list and asks item 056 to confirm A or B before its RED. The contract draft's default said "B replaces A in the same item" once point 6 is adopted, so its own condition points to B. This item confirms A anyway: point 6 fills its templates per site, and for the project argument of `orq run` the "not a directory" outcome takes item 003's not-a-Shipcraft refusal. So this site needs no new template, and the change stays one arm. If the owner prefers B, it replaces this item's choice before the RED, not after.
2. The arm, not a check of `project.is_dir()` before the read.
   - The question is whether the file `<project>/.shipcraft.toml` exists. The OS answers it on the read: `ENOTDIR` means a part of the path is not a folder, so the file cannot exist.
   - An `is_dir()` check would miss `viafile` (a real folder whose `.shipcraft.toml` symlink runs through a file), which the read sees as `ENOTDIR`. That case then matches the dangling symlink, which gives `Ok(None)` today.
   - `status()` keeps its own `is_dir()` check. It never runs for a file now, because `dry_run` refuses at `roles()` first.
3. Other errors stay `Failed`, and the arm keys on `NotADirectory` itself.
   - `EISDIR` (a folder named `.shipcraft.toml`), `ELOOP` (a symlink loop) and `EACCES` mean a `.shipcraft.toml` entry is there and cannot be read: "fix .shipcraft.toml" is the right Next for them.
   - The tests use the folder and the symlink loop as controls, not mode 000: a test run as root reads a mode-000 file.
   - The loop is the root-proof control that the arm does not test `exists()`: `loopy/.shipcraft.toml` does not "exist" for `Path::exists`, yet it must stay `Failed`. A check on `IsADirectory` alone would miss it too.
4. The project in the first line is the argument as typed, as today. `afile/` prints `afile/ does not use Shipcraft`. The core takes `project: &str` and does not change.
5. One record file and one row (Status choice 3). The record id is `pr8-ce87472bf484-F3`, the id the notes list first for this defect; the record names `pr8-65711026657a-F2` and holds both reproductions.
6. The records name the pre-fix sha as a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08, where both repros were rechecked. The item branches from a later main (after item 053); the defect is the same there (fact 13). The fix's sha is not in the record: the GREEN cannot know it. The table's "Fixed by" cell names this item; the orchestrating session may add the merge sha later, as a mechanical change.
7. The repository is public. The record has no local path, user name or session folder: the repro script makes its own folder with `mktemp -d`, and other paths are written `<tmp>`. The probe source is named by PR, probe sha and finding, not by a file of the notes repository.
8. The CLI cases run the real binary with `PATH` set to `<root>/bin:/usr/bin:/bin`, fakes named `git`, `gh`, `codex` and `claude` in `<root>/bin`, and the git and session variables removed. Today `dry_run` refuses before any of them, so the fakes never run. If a later change reordered that, a case fails by name instead of reaching a real program or the real repository (the hook runs these tests inside a commit, with `GIT_DIR` set).

## Behavior

### `ShipcraftCli::roles` (`orq-adapter-shipcraft`)

- `roles()` reads `<project>/.shipcraft.toml` as today. A read that fails with `ErrorKind::NotFound` or `ErrorKind::NotADirectory` returns `Ok(None)`. Every other read error returns `Failed { what: ".shipcraft.toml", detail: "cannot read <path>: <error>" }`, as today. Parsing does not change. It never runs the program.
- So `dry_run`, unchanged, gives the not-a-Shipcraft refusal for a file as the project in `orq run`, `orq run --dry-run` and the PR paths. Not in `--worktree` or `--draft`, which refuse before `dry_run` (Limits).

### Outcomes of the read (the contract)

| `<project>` and its `.shipcraft.toml` | `roles()` | first line of the refusal |
|---|---|---|
| a regular file, or a symlink to one | `Ok(None)` | `orq refused: <project> does not use Shipcraft (no .shipcraft.toml)` |
| a path below a regular file (`afile/sub`), or `afile/` | `Ok(None)` | the same |
| a folder whose `.shipcraft.toml` is a symlink through a regular file | `Ok(None)` | the same |
| missing, an empty folder, a dangling `.shipcraft.toml` symlink (unchanged) | `Ok(None)` | the same |
| a folder whose `.shipcraft.toml` is a folder (unchanged) | `Failed`, `what` `.shipcraft.toml` | `orq refused: .shipcraft.toml failed` |
| a `.shipcraft.toml` symlink loop (unchanged) | `Failed`, `what` `.shipcraft.toml` | `orq refused: .shipcraft.toml failed` |
| an unreadable or invalid `.shipcraft.toml`, or any other read error (unchanged) | `Failed`, `what` `.shipcraft.toml` | `orq refused: .shipcraft.toml failed` |

### Docs (in the GREEN commit)

The GREEN creates the folder `docs/escapes/` with two files. It writes them with the text below, between the outer four-backtick fences, without the fences. In `docs/README.md` it adds one row to the folder table, right after the `items/` row:

```text
| `escapes/` | Defects that passed review and were found later, each with its reproduction and pre-fix sha, kept as a benchmark |
```

It changes nothing else under `docs/`.

`docs/escapes/README.md`:

````markdown
# Escapes: defects that passed review

This folder records defects that got past orq's RED, GREEN and review and were found later by a probe (a session that runs adversarial cases against a PR's head). Each record keeps the reproduction, as a self-contained script with fake tools only; the sha where the defect still reproduced before its fix (the pre-fix sha); the rule it breaks; its root cause; and the item that fixed it.

Why: each fix can later be reverted on a copy of the repository. The pre-fix sha and the reproduction then give a benchmark of real defects, and a new review or test method can be scored on whether it catches them. So a record keeps its reproduction and its pre-fix sha after the fix lands.

A record is `<escape id>.md`. The id is `pr<PR number>-<probe sha, 12 hex>-F<finding>`. When two findings are one defect, one record holds both and the table names both.

Severity is one of crash, data_or_access, wrong_result or message. Release is the first release that shipped the defect, the tag the fixing item's `Fixes release:` line names.

| Escape | Pre-fix sha | Probe sha | PR final sha | Severity | Release | Fixed by |
|---|---|---|---|---|---|---|
| [pr8-ce87472bf484-F3](pr8-ce87472bf484-F3.md), with pr8-65711026657a-F2: a file named as the project gives ".shipcraft.toml failed" | a39c229a5727 | ce87472bf484, 65711026657a | 519d5208829d | message | shipcraft-orchestrator-v0.1.0 | item 056 |
````

`docs/escapes/pr8-ce87472bf484-F3.md`:

````markdown
# pr8-ce87472bf484-F3: a file named as the project gives ".shipcraft.toml failed"

- Same defect: pr8-65711026657a-F2 (the item file's path given as the project).
- Found by: two probes of PR #8 (`orq run --dry-run`), at its heads ce87472bf484 (finding F3) and 65711026657a (finding F2). Both still reproduced at the PR's final head 519d5208829d.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.1.0 (PR #8, squashed as b1cdc6c).
- Fixed by: item 056 (`docs/items/item-056-file-as-project.md`).
- Severity: message. The exit code is already 1 and `shipcraft` never runs; only the refusal is wrong.
- Class: boundary.

## Rule

Item 003, decision 3: "A project uses Shipcraft when `<project>/.shipcraft.toml` exists." Its Behavior, step 1: "Read the roles from `<project>/.shipcraft.toml`. No such file: refused as not a Shipcraft project, and `shipcraft` is never run."

## Reproduction

Build `orq` at the pre-fix sha in a separate copy, so your own checkout and target folder stay as they are: `git worktree add --detach <tmp>/pre a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08`, then in `<tmp>/pre` run `CARGO_TARGET_DIR=<tmp>/target cargo build --locked -p orq-cli`. The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`.

Then run this script with the binary's path (`<tmp>/target/debug/orq`), absolute or relative to the folder you run it from. It uses a fake `shipcraft` only.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
T=$(mktemp -d); cd "$T" || exit 1
mkdir -p bin proj/docs/items
# Fake shipcraft: records that it ran, then fails.
printf '#!/bin/sh\necho SHIPCRAFT_RAN >&2\nexit 3\n' > bin/shipcraft; chmod +x bin/shipcraft
PATH="$T/bin:/usr/bin:/bin"
touch afile
printf '[roles]\nred = "codex"\ngreen = "claude"\n' > proj/.shipcraft.toml
printf '# Item 002: x\n' > proj/docs/items/item-002-x.md
echo '--- F3: the project is a regular file'
"$ORQ" run afile 009 --dry-run 2>&1; echo "exit $?"
echo '--- F2: the project is the item file (item and project swapped)'
"$ORQ" run proj/docs/items/item-002-x.md 002 --dry-run 2>&1; echo "exit $?"
echo '--- control: the project does not exist'
"$ORQ" run nodir 009 --dry-run 2>&1; echo "exit $?"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
--- F3: the project is a regular file
orq refused: .shipcraft.toml failed
Why: cannot read afile/.shipcraft.toml: Not a directory (os error 20)
Next: fix .shipcraft.toml and run again
exit 1
--- F2: the project is the item file (item and project swapped)
orq refused: .shipcraft.toml failed
Why: cannot read proj/docs/items/item-002-x.md/.shipcraft.toml: Not a directory (os error 20)
Next: fix .shipcraft.toml and run again
exit 1
--- control: the project does not exist
orq refused: nodir does not use Shipcraft (no .shipcraft.toml)
Why: orq runs items only in projects that use Shipcraft
Next: run `shipcraft init` in the project, or name a project that uses Shipcraft
exit 1
```

`SHIPCRAFT_RAN` never appears. `orq run afile 009` without `--dry-run` gives the same refusal. The OS error text and number are macOS's; Linux prints the same words.

## Expected

The not-a-Shipcraft refusal, exit 1, as for a missing path, with or without `--dry-run` (not with `--worktree`, which refuses earlier at the item). For F3:

```text
orq refused: afile does not use Shipcraft (no .shipcraft.toml)
Why: orq runs items only in projects that use Shipcraft
Next: run `shipcraft init` in the project, or name a project that uses Shipcraft
```

For F2 the first line names `proj/docs/items/item-002-x.md`.

## Root cause

`crates/orq-adapter-shipcraft/src/lib.rs` at the pre-fix sha, lines 145 to 157, `ShipcraftCli::roles`: `read_to_string(<project>/.shipcraft.toml)` maps only `ErrorKind::NotFound` to `Ok(None)`, "no config" (line 149). When `<project>` is a regular file, the OS returns `ENOTDIR` (`ErrorKind::NotADirectory`). That falls to the generic arm and becomes `ToolError::Failed { what: ".shipcraft.toml", .. }`, which the core's `tool_refusal` prints as ".shipcraft.toml failed" with "Next: fix .shipcraft.toml". The core's `dry_run` gives the not-a-Shipcraft refusal only from `Ok(None)`.

## Fix

`roles()` maps `ErrorKind::NotADirectory` to `Ok(None)` too. Other read errors (a folder named `.shipcraft.toml`, a symlink loop, no permission, bad TOML) stay ".shipcraft.toml failed". The arm reads:

```rust
Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
    return Ok(None);
}
```

The tests are `crates/orq-adapter-shipcraft/tests/roles_not_a_directory.rs` and `crates/orq-cli/tests/run_file_project.rs`.

## Reverting for a benchmark

On a copy of the repository, replace that arm in `ShipcraftCli::roles` with the pre-fix line `Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),`, or build the pre-fix sha directly. Then these seven tests fail: `regular_file_project_has_no_config`, `symlink_and_subpath_projects_have_no_config` and `config_symlink_through_a_file_has_no_config` in the first file; `file_project_absolute_is_not_shipcraft`, `file_project_relative_as_typed_with_and_without_dry_run`, `item_file_as_project_is_not_shipcraft` and `symlink_and_subpath_project_is_not_shipcraft` in the second. These three are controls and still pass: `other_read_errors_stay_failed`, `missing_path_and_empty_folder_have_no_config` and `folder_named_config_stays_config_failed`. The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- `orq run <file> <item> --draft` still refuses with `--draft needs … in <file>` and `Why: cannot read .shipcraft.toml: Not a directory (os error 20)` (fact 9). That refusal is accurate about the flag, and without `--draft` the person gets this item's refusal. A later item (area `shipcraft`, `Fixes release: shipcraft-orchestrator-v0.24.0`) can map `NotADirectory` to `Ok(false)` in `draft_allowed`, with one case. It goes to the follow-up list.
- `orq run <file> <item> --worktree` still refuses at the item load with `item file docs/items cannot be read` and `Next: fix the item file and run again` (fact 8), a Next line that cannot be followed. It is a sibling site of the same root cause (a read that maps only `NotFound`). A later item can check the project in `run_in_worktree` step 1 or map `NotADirectory` in `ItemFiles::find` to `NotFound` (area `item-files`, `Fixes release:` the tag that shipped `--worktree`). It goes to the follow-up list.
- `ShipcraftReport::delivery` (`orq report`, item 041) maps only `NotFound` too. With a file as the project, `orq report` refuses earlier at git, with a Next line that can be followed (fact 10), so it is not this defect. Only a git checkout whose `.shipcraft.toml` path runs through a file reaches it. It goes to the follow-up list as a note.
- `ShipcraftBriefs::brief` maps only `NotFound` too (`lib.rs` 211). It runs after `dry_run`, so a file as the project never reaches it.
- Point 6's other path templates ("does not exist" for a missing path among them) are filled by the items that touch those sites (spec-06).
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. The change is a pure read of a local path, with no outside system. The CLI cases already run the real binary with a fake `shipcraft`.

## Frozen interface

Nothing is added or changed. The tests call these existing items, whose signatures stay exactly as on main:

```rust
// orq-core (crates/orq-core/src/lib.rs), unchanged
pub trait ShipcraftRead {
    /// `Ok(None)` when the project has no `.shipcraft.toml`. Never runs the program.
    fn roles(&self) -> Result<Option<Roles>, ToolError>;
    fn status(&self) -> Result<ProjectStatus, ToolError>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolError {
    Missing { program: String },
    Refused(Refusal),
    Failed { what: String, detail: String },
}

// orq-adapter-shipcraft (crates/orq-adapter-shipcraft/src/lib.rs), unchanged
impl ShipcraftCli {
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli;
}
impl ShipcraftRead for ShipcraftCli { /* roles: NotFound and NotADirectory give Ok(None) */ }
```

The binary: `orq run <project> <item> [--dry-run]`, unchanged. The refusal is item 003's, unchanged, three lines on stderr, nothing on stdout, exit 1:

```text
orq refused: <project as typed> does not use Shipcraft (no .shipcraft.toml)
Why: orq runs items only in projects that use Shipcraft
Next: run `shipcraft init` in the project, or name a project that uses Shipcraft
```

## Acceptance criteria (countable)

Criteria 1 to 10 are each one `#[test]` function, with the name given. Criterion 11 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured at a39c229; main after item 053 has the same `roles()`); "control" marks a case that passes before and after.

### In `orq-adapter-shipcraft` (`crates/orq-adapter-shipcraft/tests/roles_not_a_directory.rs`)

A new file. Its helpers are copied from `shipcraft_cli.rs` and keep only what this file uses (clippy runs with `-D warnings`): `Temp` (with the folder prefix `item056-`), `quoted`, `fixture`, and `fake(temp, "status.txt", "empty.txt", 0)`, which writes `<root>/bin/shipcraft` that appends its arguments to `<root>/args`. It imports `orq_adapter_shipcraft::ShipcraftCli` and `orq_core::{ShipcraftRead, ToolError}`. No fixture is added. In every case, `<root>/args` does not exist at the end (the program never ran).

1. `regular_file_project_has_no_config`. A regular file as the project. `<root>/afile` is an empty file. `ShipcraftCli::with_program(&<root>/afile, &program).roles()` is `Ok(None)`. Fails at the base.
2. `symlink_and_subpath_projects_have_no_config` (boundary of 1). Each is `Ok(None)`: `<root>/alink`, a symlink (`std::os::unix::fs::symlink`) to `<root>/afile`; and `<root>/afile/sub`. Fails at the base.
3. `config_symlink_through_a_file_has_no_config`. A real folder whose `.shipcraft.toml` runs through a file. `<root>/viafile` is a folder; `<root>/viafile/.shipcraft.toml` is a symlink to `<root>/afile/x`, where `afile` is a regular file. `roles()` for `<root>/viafile` is `Ok(None)`. Fails at the base.
4. `other_read_errors_stay_failed` (control, boundary of 1 to 3). (a) `<root>/dirtoml` is a folder and `<root>/dirtoml/.shipcraft.toml` is a folder. (b) `<root>/loopy` is a folder and `<root>/loopy/.shipcraft.toml` is a symlink to itself (`symlink(".shipcraft.toml", <root>/loopy/.shipcraft.toml)`). For each, `roles()` is `Err(ToolError::Failed { what, detail })` with `what == ".shipcraft.toml"` and `detail` starting with `cannot read <that folder>/.shipcraft.toml` (the path's `display()`). No mode-000 case: a root user reads it.
5. `missing_path_and_empty_folder_have_no_config` (control). A missing path, `<root>/nodir`, and an empty folder, `<root>/emptydir`, are each `Ok(None)`.

### In `orq-cli` (`crates/orq-cli/tests/run_file_project.rs`)

A new file. Its helpers are copied from `run_dry_run.rs` and keep only what this file uses: `Temp` (prefix `item056-`), `quoted`, `fixture`, `fake`, `project(temp)` (the folder `project with spaces` with `.shipcraft.toml` and the item files 001 and 002 from the fixtures) and `text`. Two helpers are new:
- `tripwires(temp: &Temp)` writes `<root>/bin/git`, `<root>/bin/gh`, `<root>/bin/codex` and `<root>/bin/claude`, mode 755, each `#!/bin/sh` that appends its own name and a newline to `<root>/ran`, then exits 3.
- `invoke_in(temp: &Temp, dir: &Path, args: &[&str]) -> Output` is `invoke` from `run_dry_run.rs` with three changes: `.current_dir(dir)`; `PATH` set to `<root>/bin:/usr/bin:/bin` (not the inherited `PATH`); and `env_remove` of `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` and `ORQ_SESSION`. It runs `env!("CARGO_BIN_EXE_orq")`.

Every case calls `fake(&temp, "status.txt", "empty.txt", 0)` and `tripwires(&temp)` first.

`not_shipcraft(p)` is the expected stderr, exactly these three lines, each ending in `\n`:
- `orq refused: <p> does not use Shipcraft (no .shipcraft.toml)`
- `Why: orq runs items only in projects that use Shipcraft`
- ``Next: run `shipcraft init` in the project, or name a project that uses Shipcraft``

In every case, the exit code is 1, stdout is empty, and neither `<root>/args` nor `<root>/ran` exists at the end.

6. `file_project_absolute_is_not_shipcraft`. A regular file as the project, absolute. `<root>/afile` is an empty file. `invoke_in(&temp, &temp.root, &["run", <root>/afile, "002", "--dry-run"])`: stderr equals `not_shipcraft("<root>/afile")`. Fails at the base.
7. `file_project_relative_as_typed_with_and_without_dry_run` (boundary of 6). In `<root>`: `["run", "afile", "002"]` (no `--dry-run`) gives `not_shipcraft("afile")`, and `["run", "afile/", "002", "--dry-run"]` gives `not_shipcraft("afile/")`. The sorted list of names directly in `<root>` is the same before and after the two runs (nothing like `afile.orq` is created). Fails at the base.
8. `item_file_as_project_is_not_shipcraft` (escape F2). With `project(&temp)`, `["run", "<project>/docs/items/item-002-rounds-and-sha.md", "002", "--dry-run"]` run in `<root>` gives `not_shipcraft("<project>/docs/items/item-002-rounds-and-sha.md")`. Fails at the base.
9. `symlink_and_subpath_project_is_not_shipcraft` (boundary of 6). In `<root>`, with `alink` a symlink to `afile`: `["run", "alink", "002", "--dry-run"]` gives `not_shipcraft("alink")`, and `["run", "afile/sub", "002", "--dry-run"]` gives `not_shipcraft("afile/sub")`. Fails at the base.
10. `folder_named_config_stays_config_failed` (control, boundary of 6 to 9). With `project(&temp)`, its `.shipcraft.toml` is removed and made a folder. `["run", <project>, "002", "--dry-run"]`: stderr has exactly three lines; the first is `orq refused: .shipcraft.toml failed`, the second starts with `Why: cannot read `, and the third is `Next: fix .shipcraft.toml and run again`.

### Docs (no test; the orchestrating session checks it before the merge)

11. On the PR's head, each of these holds:
    - `test -f docs/escapes/README.md && test -f docs/escapes/pr8-ce87472bf484-F3.md` succeeds.
    - Each of the two files equals, byte for byte (`diff`), its block under Behavior: the lines inside the four-backtick fence that follows the file's name, without the fences.
    - ``grep -c '^| `escapes/` |' docs/README.md`` prints 1, and that row is the line right after the `items/` row.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes` prints nothing.
    - `grep -c 'ErrorKind::NotFound | ErrorKind::NotADirectory' crates/orq-adapter-shipcraft/src/lib.rs` prints 1 (the arm the record quotes).

    A mismatch does not reopen the GREEN (it makes one commit). The orchestrating session fixes it on main after the merge as a docs-only commit (AGENTS.md's mechanical lane) and the PR notes it.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 5 and 12):
- `crates/orq-adapter-shipcraft/tests/shipcraft_cli.rs`, item 003 criterion 16: `absent_config_and_absent_role_keys_are_distinct` (a missing `.shipcraft.toml` in a folder is `Ok(None)`) and `invalid_toml_missing_agent_and_nonrole_values_fail_config_read` (bad TOML is `Failed`, `.shipcraft.toml`). Neither path is `ENOTDIR`.
- `crates/orq-cli/tests/run_dry_run.rs`, item 003 criterion 23: `missing_config_and_shipcraft_refusal_exit_one_without_stdout` (a folder with no `.shipcraft.toml` gives the not-a-Shipcraft refusal).
- `crates/orq-cli/tests/short_flags.rs`, item 003 criterion 27: `malformed_toml_and_multiline_details_stay_in_three_line_refusals` (bad TOML stays `.shipcraft.toml failed`).
- The `Not a directory` texts in `journal_files.rs`, `shipcraft_check.rs`, `shipcraft_red_fix.rs` and `run_journaled.rs`: other reads, untouched.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) loads every `docs/items/*.md`, this file among them: its `Area:` line names one valid area and its `Fixes release:` line a well-formed tag. Whether the tag exists is checked when `orq run` starts the RED (item 040).
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"): the rule "not a directory is no such file" has criteria 1 and 6 as its ordinary cases, 2, 3, 7 and 9 as its boundaries, and 8 as the reported variant. The rule "other read errors stay Failed" has criteria 4 and 10. Criterion 5 is a control for the unchanged `NotFound` arm.

## Expected size

10 new test cases (criteria 1 to 10, one function each), at most 12. No locked case changes. Seven fail at the base (criteria 1, 2, 3, 6, 7, 8 and 9); three are controls (4, 5 and 10).

Lines, predicted:
- product code: 1 changed line in `roles()` (criteria 1 to 10), 3 after `cargo fmt`; at 1.44x, 5;
- tests: about 115 lines in `roles_not_a_directory.rs` (criteria 1 to 5) and about 170 in `run_file_project.rs` (criteria 6 to 10), helpers included;
- docs: about 20 lines in `docs/escapes/README.md`, about 105 in the record and 1 in `docs/README.md` (criterion 11).

About 415 lines in all, about 600 at 1.44x, under the 1,000-line split rule. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
