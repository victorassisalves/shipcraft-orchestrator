# Item 063: a failed write to stderr or stdout keeps orq's exit code (0.2 Flow)

Area: stderr, cli, pending

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and an escape found by a probe of main. When orq's stderr is a pipe whose reader has exited, `orq report` panics on its refusal and its usage line and exits 101 instead of 1 or 2. The cause is `eprintln!`, which panics when its write fails. The same holds for every other `eprintln!` in the binary, and for its two `println!` (`orq --version` and the `orq run --dry-run` plan) when stdout is such a pipe. Spec-06 point 1 says orq never exits 101. Item 019 already ignores a failed stdout write in `orq report`. This item makes every write of the binary do the same, and bans the print macros in the binary so the class stays closed. It also records the escape as `D10-poc057` in `docs/escapes/`.

Status: draft by Claude for the RED. Victor approved the defect-prevention work on 2026-12-09 and decided spec-06 (every recommended default), and he delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: a failed write to stderr or stdout is ignored, and the command keeps its own exit code: 0, 1 or 2. Not a new exit code for "could not write", and no retry. This is item 019's rule for stdout ("`orq report | head` never panics"), now for every write of the binary.
- choice 2: the fix is two private functions in `crates/orq-cli/src/main.rs`, `say` (stderr) and `show` (stdout), and every `eprintln!` and `println!` of `crates/orq-cli/src/main.rs` and `crates/orq-cli/src/pending.rs` calls one of them. The texts do not change by one byte. The two names are a convention for later items; no case checks them.
- choice 3: the ban is a crate attribute in `crates/orq-cli/src/main.rs`: `forbid` of `clippy::print_stdout`, `clippy::print_stderr` and `clippy::dbg_macro`, with a `reason` that clippy prints as the fix (Frozen interface). No `clippy.toml` change: that file is item 057's (fact 9 says why the two cannot share it for this ban). `forbid`, not `deny`, so no `#[allow]` can turn it off inside the crate.
- choice 4: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`: the earliest release that shipped a site this item fixes. The rule and the other candidate (v0.2.0, the `orq report` path) are in Choices 6.
- choice 5: the escape record is `docs/escapes/D10-poc057.md`, with one row in `docs/escapes/README.md`, in the format item 064 set for an id found by a POC on main. The same docs commit amends three passages of item 057 and adds this item to spec-06's table and point 1 (Docs). The orchestrating session commits them on main with this item file, before the RED, as item 055 did (Choices 8). The record's pre-fix sha is main right before that docs commit.
- choice 6: `Area: stderr, cli, pending`. `stderr` is this item's own name; no other item uses it. `cli` and `pending` name the two files the GREEN edits (`main.rs`, `pending.rs`), as items 054, 057 and 064 (`cli`) and 053 and 064 (`pending`) do. So the queue never runs this item beside 054, 057 or 064. A print macro that one of them adds therefore cannot reach this branch after its lock closed, nor reach theirs after this item merges (Choices 3).
- choice 7: the RED holds 11 cases in one new file, `crates/orq-cli/tests/closed_streams.rs`. Nine fail at the base and two are controls. That file is the escape's regression row: the RED test is the row, and the record names it.
The file is `docs/items/item-063-stderr-closed-pipe.md`, so the branch is `item/063-stderr-closed-pipe`. Run it with plain `orq run` (or a queue entry without `--draft`).

Sources. AGENTS.md (the `--fix` rule; the mechanical lane; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), ADR-004 ("Lint messages state the fix"), spec-04 (exit codes: "0 ok, 1 refused with a reason and a next step, 2 usage"; `orq status` and `orq queue` "1 … 2 usage"), spec-06 point 1 ("orq never exits 101") and its criterion 2 (item 057's `clippy.toml` ban), item 003 (`orq run --dry-run`, its usage line and its plan on stdout), item 008 (choice 11: the watcher's refusal "is written best effort and the exit happens anyway", because "`eprintln!` panics when its write fails"; `WRITE_BOUND`, `write_stderr_bounded`), item 030 (its Limits: a non-UTF-8 argument panics in the child's `std::env::args()`, item 057's), item 019 (The command line: a usage error "exits 2", a refusal "exit 1; nothing on stdout", "a write error is ignored … `orq report | head` never panics"), item 040 (the `Fixes release:` line), item 023 (the `Area:` line), item 049 (`--draft`), items 054 and 057 (choice 13 and choice 7: an item that edits `main.rs` names `cli`), items 055, 056 and 057 (the shape of an escape item and its record), items 019, 020 and 056 (structure, tone, Limits). A grep of the roadmap, the PRD, the ADRs and items 003, 008, 012, 013, 017, 028, 030 and 053 for `panic`, `101`, `EPIPE`, `SIGPIPE` and a closed pipe finds no rule against choice 1; item 008 choice 11 is the same rule for one write. The probe: POC-057 phase B1 (a black-box hostile-environment matrix of orq, with two blind validators per defect), defect D10, finding `P:report:F1`, run on orq main 4e6f01e. Code read at 7e3ea91 and unchanged on main e3ed115 (`git diff 7e3ea91 e3ed115 -- crates/orq-cli/src` is empty): `crates/orq-cli/src/main.rs` (every print macro: lines 568, 870, 878, 885, 895, 905, 943, 998, 1002, 1034, 1057, 1263, 1295, 1314, 1496, 1503, 1510, 1539, 1559, 1566; `draft_refusal` 794, `write_stderr_bounded` 137, `write_stdout_bounded` 152, `finish` 406, `slot_notice` 446, `report` 1011, `status` 1277, `queue` 1480), `crates/orq-cli/src/pending.rs` (lines 51 and 74), `crates/orq-cli/build.rs`, `Cargo.toml` (the workspace lints), `ShipcraftCli::draft_allowed` and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - `orq report <missing path>` and `orq report` with no argument exit 101 when stderr is a pipe whose reader has exited. They should exit 1 and 2. Rust ignores SIGPIPE, so the write fails with EPIPE, and `eprintln!` panics on a failed write.
  - Every other print macro of the binary does the same: the usage lines of `orq`, `orq run`, `orq status`, `orq queue` and `orq pending`, their refusals, and on stdout `orq --version` and the `--dry-run` plan. Every path measured exits 101 (fact 2).
  - Spec-06 point 1: "orq never exits 101". A script that checks for 1 or 2 gets 101.
  - Nothing stops a new `eprintln!` from bringing it back.
- Success signal, with the real binary, fake `shipcraft` only, and a pipe whose reading end is closed before orq starts:
  - `orq report <tmp>/none` exits 1 and `orq report` exits 2 with that pipe as stderr (they exit 101 today).
  - `orq --version` and `orq run <project> 002 --dry-run` exit 0 with that pipe as stdout.
  - With stderr and stdout open, every text is as today.
  - `crates/orq-cli/src/main.rs` and `pending.rs` hold no print macro, and `cargo clippy --workspace --all-targets --locked -- -D warnings` fails on any `eprintln!`, `println!`, `eprint!`, `print!` or `dbg!` added to `crates/orq-cli/src`, with a note that names `say` and `show`.
  - `docs/escapes/D10-poc057.md` and its README row exist, with the reproduction, the pre-fix sha and no local path.
- Out of this item:
  - a failed write that blocks instead of failing (a full pipe): items 008 and 055 own it;
  - print macros in tests and in `build.rs` (they are not the product);
  - `std::env::args` and its ban in `clippy.toml` (item 057);
  - a panic that is not a write (Limits);
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - Before the RED, the orchestrating session runs criterion 12(a), then `cargo test -p orq-adapter-item-files --locked` with this file in `docs/items/` (`item_areas.rs` reads its `Area:` and `Fixes release:` lines), and commits this file, the record, the README row, the item 057 amendments and the spec-06 lines on main, as one docs commit (Choices 8; AGENTS.md's mechanical lane).
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the binary exists and its interface does not change. The RED commit holds the one new test file and the lock, `test: RED for item 063`. The RED uses exactly the file name and the eleven function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
  - The GREEN adds the attribute and the two functions, routes every print macro of `crates/orq-cli/src` on its base through them, runs `cargo fmt` and clippy, and makes one commit. It changes nothing under `docs/`.
  - Before the merge, the orchestrating session runs criterion 12(b).

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1. orq was built from `git archive` copies into separate target folders: main 7e3ea91 (release 0.28.0 plus two docs commits) for facts 2 to 12, and main e3ed115 (after item 056's merge; `crates/orq-cli/src` is the same) for facts 14 and 15. Fixed builds were second copies with a prototype of choices 2 and 3, after `cargo fmt`. A closed pipe was made in two ways: a small Python helper that creates a pipe, closes its reading end and runs orq with the writing end as stderr or stdout; and the shell form of the reproduction. Fakes only (`shipcraft` printing the `status.txt` fixture); no real agent, `shipcraft` or `gh` ran. Nothing ran in the real checkout.

1. The probe. POC-057 B1, finding `P:report:F1`, on orq main 4e6f01e7d4ecbd2fc7fe1e5507dd8b4c112ef6f5: `orq report <tmp>/none` exits 1 and `orq report` exits 2 with stderr to a file, and both exit 101 with stderr a closed pipe. Two blind validators reproduced it. Validator B's controls: with the pipe kept open (`| cat`) usage exits 2, and `orq report <none> 2>&1 | head -1` exits 1, because the reader is still there when orq writes. From 4e6f01e to 7e3ea91, `crates/orq-cli/src` gained 39 lines (item 052's card gate), with one more `eprintln!("{refusal}")` (line 895).
2. At 7e3ea91 every path below exits 101 with the stream named as a closed pipe and the other one to `/dev/null`. The first set ran three times each (20 paths, 60 runs, all 101); the second set once each, as sub-cases of the criteria (all 101):
   - first set, stderr: `orq`, `orq bogus`, `orq run`, `orq report`, `orq status`, `orq queue`, `orq pending` (usage; 2 expected); `orq run <none> 002 --dry-run`, `orq run <project> 002 --queue=<nofile>`, `orq run <project> 002 --notify=/nonexistent/x`, `orq report <none>`, `orq status <nofile>`, `orq queue <nofile>`, `ORQ_SESSION=x orq queue <nofile>`, `orq pending <nofile>` (refusals; 1 expected);
   - first set, stdout: `orq --version`, `orq run <project> 002 --dry-run` with a fake `shipcraft` (0 expected); both streams closed: `orq --version`, that plan, `orq report <none>`;
   - second set, stderr: `orq run --dry-run`, `orq report --bogus`, `orq report a b c`, `orq bogus` (2 expected); `orq report <none> --json`, `orq run <none> 002 --queue=<nofile>`, `orq run <none> 002 --notify=/nonexistent/notify`, `ORQ_SESSION=963 orq queue <nofile>` (1 expected).
   With the stream to a file, each path of the first set gives its expected code and text.
3. Controls at 7e3ea91 that already pass: `orq run <none> 002` without `--dry-run` exits 1 with stderr a closed pipe, 3 of 3 (and once more at e3ed115). Its refusal goes out through `finish` and `write_stderr_bounded`, which ignores the error. The report notices, the progress lines, `slot_notice`, the queue's lines and the stdout of `orq report`, `orq status` and `orq pending` already use `let _ = writeln!`.
4. The print macros at 7e3ea91 and at e3ed115 (`grep -nE 'e?print(ln)?!|dbg!'`): 20 sites in `main.rs` (18 `eprintln!`, 2 `println!`) and 2 `eprintln!` in `pending.rs`. No other crate's `src` has one, and no comment in `main.rs` or `pending.rs` names a print macro. Outside the product: `crates/orq-cli/build.rs` (2 `println!("cargo:…")`) and 10 `eprintln!` in tests: `orq-adapter-agent/tests/children.rs` and `review_round1.rs`, and 8 locked files of `orq-cli/tests` (`queue.rs`, `queue_card.rs`, `queue_restart.rs`, `queue_resume.rs`, `queue_signals.rs`, `queue_slots.rs`, `queue_wait_lines.rs`, `status_card.rs`).
5. The prototype of choices 2 and 3 at 7e3ea91: `say` and `show` as under Behavior, 20 call sites changed in `main.rs` and 2 in `pending.rs`. After `cargo fmt`: `main.rs` 51 lines added and 44 removed (with the earlier two-line attribute; the six-line block of fact 15 adds 4), `pending.rs` 2 and 2. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass.
6. On the fixed build every path of fact 2 gives its expected code, 3 of 3, and every text with the stream to a file is the same as at 7e3ea91.
7. The ban works. An `eprintln!("x")` and a `println!("y")` added to `pending.rs` fail clippy with "use of `eprintln!`" and "use of `println!`". An `#[allow(clippy::print_stderr)]` on that function fails with E0453, "allow(clippy::print_stderr) incompatible with previous forbid". A second run with `eprint!("a")`, `print!("b")`, `dbg!(1)` and `writeln!(std::io::stderr(), "c").unwrap()` added fails with four errors: "use of `eprint!`", "use of `print!`", "the `dbg!` macro is intended as a debugging tool" and (from the default `clippy::explicit_write`) "use of `writeln!(stderr(), ...).unwrap()`". The attribute does not reach the test crates or `build.rs`, so their print macros stay allowed.
8. The 11 cases of Acceptance criteria (as first drafted, before the `--draft` sub-case and the source scan), written in a scratch copy: on the fixed build all 11 pass. At 7e3ea91 9 fail, each on 101 (or on the missing attribute), and 2 pass (criteria 5 and 10, the controls). Each sub-case of a failing case exits 101 at 7e3ea91 on its own. The whole `orq-cli` suite then (51 files, this one among them) ran on the fixed build with `--no-fail-fast`: 201 cases passed and one failed, `run_start_areas.rs`'s `other_checkout_branch_uses_main_areas_for_refused_and_successful_fresh_worktrees`, after 53 s under the parallel load; run alone on the same binary, its file passed (3 of 3, 2.7 s). Item 056's fact 5 saw the same kind of load-only failure in `run_fix.rs`.
9. Sharing `clippy.toml` with item 057, measured with a scratch `clippy.toml`:
   - At the root, `disallowed-methods = ["std::env::args"]` reports `std::env::args` in `orq-cli` (1 error).
   - Adding `disallowed-macros = ["std::eprintln", "std::println", …]` at the root stops the build at `crates/orq-cli/build.rs`, whose `println!("cargo:…")` lines are how Cargo reads a build script. It would also hit the 10 test sites of fact 4, 8 of them in locked files.
   - A second `clippy.toml` in `crates/orq-cli/` replaces the root one for that crate; it does not merge. With it (`disallowed-macros = ["std::eprintln"]`), the `std::env::args` error is gone and only `eprintln!` errors remain. So a crate file would silently drop item 057's ban where it matters.
   - The ban cannot be a lint level in `Cargo.toml` either: `[workspace.lints]` reaches every crate's tests and build scripts, and a crate with `[lints] workspace = true` (as `orq-cli` has) cannot add levels of its own.
   - So this item touches no `clippy.toml` and no `Cargo.toml`. The crate attribute bans the macros in the product only and leaves `clippy.toml` to item 057.
10. Two scratch copies built into one target folder share stale artifacts: `git archive` gives every file the commit's time, so Cargo reused the fixed binary for the base copy. Each copy then got its own target folder. The RED and the GREEN run in one checkout, so this does not reach them.
11. The reproduction script under Behavior, run twice against the 7e3ea91 build from the scratch folder with a relative path, printed the "Observed at the pre-fix sha" block both times. Against the fixed build it printed exit 1, 2 and 2 on the three closed-pipe lines.
12. Header facts. `git blame` on the print macros: `eprintln!("{USAGE}")`, the dry-run `eprintln!("{refusal}")`, `println!("{plan}")` and the `--version` `println!` come from b1cdc6c (#8). `git show b1cdc6c:crates/orq-cli/src/main.rs` already has these 5 macros, and `git tag --contains b1cdc6c --sort=v:refname` lists `shipcraft-orchestrator-v0.1.0` first. `orq report`'s usage line comes from 751f80e (item 019), first in `shipcraft-orchestrator-v0.2.0`; its refusal line now blames to d9771b2 (item 041, v0.16.0) only because item 041 rewrote that block, and 751f80e already had it. `stderr` is a valid area name (`valid_area`: 1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`), and no item file on main names it. The first draft of this file, copied into `docs/items/` of a scratch copy, passed every `orq-adapter-item-files` test (`item_areas.rs` among them).
13. `std::io::pipe` (stable since Rust 1.87) gives a test a pipe with no `unsafe` (the workspace forbids it). Dropping the reader before the spawn makes every write fail with EPIPE at once, with no sleep. On Linux the two ends are made close-on-exec atomically (`pipe2`). On macOS, where the hook runs, std calls `pipe()` and sets close-on-exec right after, so a spawn on another test thread in that window can give its child a copy of the reader. That child's orq then writes with success, and a sub-case that should exit 101 at the base passes. It can hide a base failure, never fail a correct build; one lock around pipe creation and spawn in the test file removes it (Helpers).
14. On main e3ed115, `orq run <none> 002 --draft` exits 1 with its three-line `--draft` refusal when stderr is open, and 101 when stderr is a closed pipe. `<none>/.shipcraft.toml` does not exist, so `ShipcraftCli::draft_allowed` returns `Ok(false)` and `draft_refusal` refuses (main.rs:870) before any tool runs.
15. A second prototype at e3ed115 routes the 22 sites through two local macros with the same bytes as `say` and `show`, under the six-line attribute of the Frozen interface. `cargo clippy -p orq-cli --all-targets --locked -- -D warnings` passes. The whole `orq-cli` suite (51 files, `run_file_project.rs` of item 056 among them; this item's file not included) passes: 196 cases, 0 failed. With stderr a closed pipe, `orq run <none> 002 --draft` and `orq report <none>` exit 1, `orq report` and `orq bogus` exit 2. A scan of both source files for `println!(`, `print!(`, `eprintln!(`, `eprint!(` and `dbg!(` finds nothing. In a scratch crate under the pinned clippy, an `eprintln!` under that attribute fails with "use of `eprintln!`" and the note "write through say or show, which ignore a failed write (item 063)", and a private `fn say` at the crate root is callable as `crate::say` from a child module. `rustfmt` writes the attribute as the six lines of the Frozen interface.

## Choices

1. Ignore the failed write; keep the exit code.
   - Spec-06 point 1 lists every way a command may end: 0, 1, 2 or 128 + n. A failed write to a dead reader is not one of them, and nobody is left to read a message about it.
   - Item 019 already chose this for stdout, and items 008, 028, 030 and 053 for their lines (fact 3). One rule for every write is easier to keep.
   - A new exit code would break the scripts spec-04's codes serve.
2. `say` and `show`, not `catch_unwind` around `main` and not a custom panic hook.
   - A caught panic still prints a panic message (here to a dead stderr) and needs an exit code chosen far from the cause. The functions keep each call site's own code.
   - Two functions, one per stream, keep each call site one line: `say(refusal)`, `say(REPORT_USAGE)`.
   - `say` writes with `writeln!(std::io::stderr(), "{text}")`, as `write_stderr_bounded` does. stderr is unbuffered, as for `eprintln!`, so the bytes are the same. `show` locks stdout, writes and flushes, as `report` does.
   - Both stay private. `pending.rs`, a child module of the crate root, calls `crate::say`; private items of the crate root are visible to it (fact 15).
3. The crate attribute, not `clippy.toml` or `Cargo.toml` (fact 9).
   - `disallowed-macros` in the root `clippy.toml` bans the macros in every crate and every target: it breaks `build.rs` and 8 locked test files.
   - A `clippy.toml` in `crates/orq-cli/` replaces the root file for that crate, so item 057's `std::env::args` ban would vanish there.
   - A crate with `[lints] workspace = true` cannot add its own lint levels, so neither `Cargo.toml` can hold the ban. This attribute is the repository's first lint level in source; item 057's choice 4 gains that exception (Docs).
   - `clippy::print_stdout` and `clippy::print_stderr` are restriction lints made for this: they flag `print!`, `println!`, `eprint!` and `eprintln!`. `clippy::dbg_macro` flags `dbg!`, which writes to stderr the same way. An inner attribute in `main.rs` covers the binary crate and its modules (`pending.rs`), and no test crate or build script.
   - `forbid` keeps a later `#[allow]` from reopening the class (fact 7).
   - The `reason` is how the ban states its fix (ADR-004): clippy prints it as a note under every hit (fact 15).
   - Items 057 and 064 also edit `main.rs` and share `cli` with this item, so the queue runs them one after the other. Whichever lands second starts its RED from a main that already has the other. If 057 is on main at this item's RED, the GREEN routes 057's print macros too. If this item is on main at 057's RED, 057's refusal is written with `say`: the docs commit amends 057's Frozen interface to say so. Never fix a lint failure with a commit after a closed lock.
4. A test that reads the source.
   - Clippy lints do not run under `cargo test`, and the commit hook runs only the locked tests. So the hook enforces the ban through criterion 11's scan of `main.rs` and `pending.rs`; the attribute keeps later modules and the CI `lint` job honest. Without the scan, a GREEN could add the attribute, route only the sites the other cases run (16 of 22), and close the lock.
   - Criterion 11 locks the attribute block, so a later change cannot drop it quietly. The block is exact, as `cargo fmt` writes it, so the GREEN may not reorder the lints or change the reason.
   - It reads the files with `include_str!`; no test reads `docs/`. A check that reads one crate's own source stays in that crate's tests; `orq-arch` (item 057's `clippy_bans.rs`) checks workspace files.
5. One test file, run against the real binary.
   - The closed pipe is made in the test with `std::io::pipe()`, and the reader is dropped before the spawn (fact 13).
   - Each case runs with `PATH` set to `<root>/bin:/usr/bin:/bin`, `TMPDIR` set to `<root>/tmp`, and without `ORQ_SESSION`, `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` or any `GH_*` or `GITHUB_*` variable, as `report.rs` does. So a test run inside the commit hook reaches no real repository, no real `shipcraft` and no real `gh`.
   - The cases check exit codes as `Some(code)`, so a build that dies by a signal also fails. A closed stream cannot be read, so the texts are checked once with open streams (criterion 10).
6. `Fixes release: shipcraft-orchestrator-v0.1.0`.
   - The rule: the earliest release that shipped a site this item fixes, because reverting this item brings back every site.
   - b1cdc6c (#8) shipped `orq`'s usage line, the dry-run refusal, the plan and `--version` through print macros, first in v0.1.0 (fact 12). Criteria 3, 4, 8 and 9 catch them.
   - The other candidate is v0.2.0, the release of `orq report` (item 019), the path the probe named. The record names both.
   - No `Reported at:` line: the probe's notes give the date (2026-12-09) but no time.
7. The repository is public. The record has no local path, user name or session folder: the build uses `mktemp -d` and `git archive`, the reproduction makes its own folder with `mktemp -d`, and other paths are written `<tmp>`. The probe is named as POC-057 B1, defect D10, finding `P:report:F1`, not by a file of the notes repository.
8. The record goes on main before the RED, as item 055's choice 8 does, not in the GREEN commit.
   - The benchmark later reverts the fix. The record must survive that revert.
   - The pre-fix sha is main right before the docs commit, where criterion 12(a) reproduced the defect. Main at the RED's start may hold later merges of other items. Criterion 12(b) checks that the pre-fix sha is an ancestor of the RED commit, and the lock proves the RED's own base still fails 9 cases.
   - The README row and the sentence for a non-PR id go in the same commit. The other escape items each add a row; done as docs commits on main, one after another, the rows do not conflict.

## Behavior

### The binary (`orq-cli`)

- `crates/orq-cli/src/main.rs` starts with its two `//!` lines, then the attribute block of the Frozen interface. No comment in `main.rs` or `pending.rs` names a print macro followed by `(` (criterion 11 scans for that text).
- `say(text)` writes `text` and a newline to stderr and ignores the result. `show(text)` locks stdout, writes `text` and a newline, flushes, and ignores both results. Neither panics, retries or changes anything else.
- Every `eprintln!("{x}")` and `eprintln!("{}", x)` in `crates/orq-cli/src` becomes `say(x)` (`crate::say(x)` in `pending.rs`); a multi-line `eprintln!("…", a, b)` becomes `say(format_args!("…", a, b))`. `println!("{plan}")` becomes `show(plan)`, and `println!("orq {}", env!("ORQ_VERSION"))` becomes `show(format_args!("orq {}", env!("ORQ_VERSION")))`. Each call site keeps its `return ExitCode::from(…)` or `ExitCode::SUCCESS`.
- The texts, their order and the stream each one goes to do not change. With stderr and stdout open, every command prints exactly what it prints today.
- Unchanged: `write_stderr_bounded`, `write_stdout_bounded`, `finish`, the progress closures, `slot_notice`, the report notices and the `let _ = writeln!` writes of `report`, `status`, `pending` and `queue`. They already ignore a failed write.

### Outcomes (the contract)

| What the command does | stream that is a closed pipe | exit today | exit after this item |
|---|---|---|---|
| a usage error of `orq`, `orq run`, `orq report`, `orq status`, `orq queue`, `orq pending` | stderr | 101 | 2 |
| a refusal written by `main.rs` or `pending.rs` (`--dry-run`, `--draft`, `--queue`, `--notify`, the card gate, the item lock, signal handlers, `report`, `status`, `queue`, `pending`) | stderr | 101 | 1 |
| a refusal written by `finish` (`orq run` without `--dry-run`) | stderr | 1 | 1 (unchanged) |
| `orq --version`, the `--dry-run` plan | stdout | 101 | 0 |
| any of the above | both | 101 | its own code |
| any command | neither | its own code and text | the same |

### Docs (a docs commit on main before the RED)

The orchestrating session writes these, between the outer four-backtick fences and without them, and commits them with this item file in one commit (Choices 8). `docs/escapes/README.md` is on main since dfec887, in item 056's columns (Escape, Pre-fix sha, Probe sha, PR final sha, Severity, Release, Fixed by), with the rows of items 056 and 055. If its header differs when the session commits, the session stops and reports instead of guessing a mapping.

In `<pre-fix sha>`, the session writes the full sha of main right before that docs commit, after criterion 12(a) passes on it. `<pre-fix 12>` is its first 12 characters. If 12(a) does not print the block exactly, the session commits none of these files, and stops and reports the output: a record whose pre-fix sha does not reproduce is worse than none.

In `docs/escapes/README.md`, the paragraph that starts ``A record is `<escape id>.md`.`` must end with item 064's sentence ``A defect found by a POC run on main has the id `<defect key>-poc<POC number>`; its Probe sha is the main the POC ran on, and its PR final sha is `none (found on main)`.`` If item 064's docs commit has not added it yet, the session appends exactly that sentence after one space. Otherwise it changes nothing in that paragraph.

and appends this row as the last row of the table:

````markdown
| [D10-poc057](D10-poc057.md): a closed stderr or stdout makes orq panic and exit 101 | <pre-fix 12> | 4e6f01e7d4ec (POC-057 B1, on main) | none (found on main) | crash | shipcraft-orchestrator-v0.1.0 | item 063 |
````

In `docs/specs/spec-06-environment-contract.md` (no rule changes; only where it is enforced):
- in the paragraph that starts `On 2026-12-09 the owner accepted`, `which is the pre-fix sha for every one of them` becomes `which is the pre-fix sha for every one of them except D10-poc057, whose record names its own`;
- after the table row of item 062, the row `| 063 (D10-poc057): a closed stderr or stdout keeps orq's exit code | D10-poc057 | 1 |`;
- point 1's line `Enforced by: item 057 (E3), including the clippy ban. Item 057 freezes the refusal's three lines.` becomes `Enforced by: item 057 (E3), including the clippy ban, for argv; item 063 (D10-poc057) for a failed write to stderr or stdout. Item 057 freezes the refusal's three lines.`

In `docs/items/item-057-argv-utf8.md` (docs only; none of its locked tests reads how the refusal is printed):
- in the Frozen interface, `` printed with `eprintln!` `` becomes `` printed with `say` (item 063) or, while item 063 is not on the base, `eprintln!` ``;
- in choice 4, right after `` Lint levels stay in `[workspace.lints]` in `Cargo.toml` `` (before the `;`), add `` , except item 063's crate attribute in `orq-cli`, which `[lints] workspace = true` cannot express per crate ``;
- in Limits, the bullet that starts `The promise covers argv bytes.` keeps its first sentence and its last sentence, and the two sentences between them become `A stderr whose reader is gone is item 063's (D10-poc057).`

`docs/escapes/D10-poc057.md`:

````markdown
# D10-poc057: a closed stderr or stdout makes orq panic and exit 101

- Found by: POC-057 phase B1, a black-box matrix of hostile environments run against orq main 4e6f01e7d4ecbd2fc7fe1e5507dd8b4c112ef6f5. Defect D10, finding `P:report:F1`, reproduced by two blind validators.
- Pre-fix sha: <pre-fix sha> (main, rechecked before the fix's RED).
- Shipped in: shipcraft-orchestrator-v0.1.0, by `orq`'s usage line, the `orq run --dry-run` refusal, its plan and `orq --version` (PR #8, squashed as b1cdc6c). The `orq report` path the probe named came in shipcraft-orchestrator-v0.2.0 (item 019).
- Fixed by: item 063 (`docs/items/item-063-stderr-closed-pipe.md`).
- Severity: crash. A panic and exit 101 instead of the exit code spec-04 gives. Low impact: it needs a stream whose reader exited before orq wrote.
- Class: environment.

## Rule

Spec-06, point 1: "orq never exits 101." Spec-04's exit codes: "0 ok, 1 refused with a reason and a next step, 2 usage". Item 019, The command line: a usage error "exits 2", and a refusal is "exit 1; nothing on stdout". Item 019 already ignores a failed stdout write: "`orq report | head` never panics".

## Reproduction

Build `orq` at the pre-fix sha in a throwaway copy, so your checkout, its git folder and its target folder stay as they are. From your clone of the repository (fetch first if the sha is missing):

```sh
B=$(mktemp -d)
mkdir "$B/pre"
git archive <pre-fix sha> | tar -x -C "$B/pre"
(cd "$B/pre" && CARGO_TARGET_DIR="$B/target" cargo build --locked -p orq-cli)
```

The toolchain is the one `rust-toolchain.toml` pins (1.99.1); rustup downloads it if it is missing. The first build needs crates.io; with the toolchain and the registry already cached, add `--offline`. The binary is `$B/target/debug/orq`. Delete `$B` when you are done.

Then run this script with the binary's path, absolute or relative to the folder you run it from. It needs no fake tool: every path refuses before it runs one.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
T=$(mktemp -d)
# closed <args>: runs orq with stderr a pipe whose reader (true) has already exited,
# stdout to /dev/null, and prints orq's exit code.
closed() { ( sleep 1; "$ORQ" "$@"; echo $? > "$T/code" ) 2>&1 >/dev/null | true; cat "$T/code"; }
echo '--- control: refusal, stderr to a file'
"$ORQ" report "$T/none" 2>"$T/err"; echo "exit $?"
echo '--- control: usage, stderr to a file'
"$ORQ" report 2>"$T/err"; echo "exit $?"
echo '--- D10: orq report refusal, stderr a closed pipe'
echo "exit $(closed report "$T/none")"
echo '--- D10: orq report usage, stderr a closed pipe'
echo "exit $(closed report)"
echo '--- same class: orq usage, stderr a closed pipe'
echo "exit $(closed)"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
--- control: refusal, stderr to a file
exit 1
--- control: usage, stderr to a file
exit 2
--- D10: orq report refusal, stderr a closed pipe
exit 101
--- D10: orq report usage, stderr a closed pipe
exit 101
--- same class: orq usage, stderr a closed pipe
exit 101
```

The panic message goes to the closed pipe, so it is not seen. The one-second sleep lets `true` exit before orq writes.

## Expected

The same exit codes as with stderr to a file: 1, 2 and 2 on the three closed-pipe lines.

## Root cause

`crates/orq-cli/src/main.rs` and `crates/orq-cli/src/pending.rs` at the pre-fix sha write their usage lines and most refusals with `eprintln!`, and `orq --version` and the `orq run --dry-run` plan with `println!`. Rust ignores SIGPIPE, so a write to a pipe with no reader fails with EPIPE, and these macros panic on a failed write. The panic exits 101. The other writes of the binary (`orq run`'s progress and its last refusal, the report notices, the views on stdout) already use `let _ = writeln!(…)` and ignore the error.

## Fix

Two functions in `orq-cli`, `say` for stderr and `show` for stdout, write a line and ignore a failed write. Every print macro of the binary calls one of them, and the texts do not change. `main.rs` forbids the print macros in the binary, and clippy prints the reason as the fix:

```rust
#![forbid(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    reason = "write through say or show, which ignore a failed write (item 063)"
)]
```

The test is `crates/orq-cli/tests/closed_streams.rs`.

## Reverting for a benchmark

On a copy of the repository, put back the print macros in `crates/orq-cli/src/main.rs` and `crates/orq-cli/src/pending.rs` and remove the attribute, or build the pre-fix sha directly. Then nine tests fail: `report_refusal_keeps_exit_one_with_closed_stderr`, `report_usage_keeps_exit_two_with_closed_stderr`, `top_level_and_run_usage_keep_exit_two_with_closed_stderr`, `run_refusals_keep_exit_one_with_closed_stderr`, `status_and_pending_keep_exit_codes_with_closed_stderr`, `queue_keeps_exit_codes_with_closed_stderr`, `version_and_plan_keep_exit_zero_with_closed_stdout`, `both_streams_closed_keep_exit_codes` and `print_macros_are_forbidden_in_the_binary`. Two are controls and still pass: `run_refusal_after_the_watcher_keeps_exit_one_with_closed_stderr` and `open_streams_keep_texts`. The reproduction prints exit 101 again.
````

## Limits and open points for later items (not tested here)

- A blocked write (a full pipe nobody reads) is not a failed write: `say` waits like `eprintln!` did. Items 008 and 055 own that case for `orq run`; the other commands write one or a few lines before they exit.
- The lints do not catch every panic on a write: `writeln!(std::io::stderr(), …).unwrap()` or `.expect(…)` would still panic. None exists in `crates/orq-cli/src` (grepped at e3ed115), and `clippy::explicit_write` already flags the unwrapped form. Other crates write no stream of the process; the agents', git's and `shipcraft`'s output goes to pipes orq reads, or to the inherited stream, which cannot panic orq.
- Panics that are not writes (an `unwrap` on bad input, the non-UTF-8 argument of `std::env::args`) are other defects. The argument is item 057's.
- `orq queue`'s children inherit its stderr. Each child is an `orq run` and gets this fix.
- Six print sites run in no case: `--draft` is run (criterion 4), but the card gate (895), the item lock (905), the signal handlers (943, 1539), `current_exe` (1510) and the queue loop's refusal (1559) need a gated project, a held lock, a signal or a broken executable path. Criterion 11's scan covers them: none of them may keep a print macro.
- Overlaps with other in-flight items. Items 054 (`report_json`), 057 (`main()`) and 064 also edit `crates/orq-cli/src/main.rs`; item 064 also edits `pending.rs`. All three share `cli` (064 also `pending`), so the queue runs them one after the other (choice 6). Item 055 (`signal`) edits `main.rs` near the watcher and may run beside this item; its Behavior writes through `write_stderr_bounded` and adds no print macro. If a later item's text would add a print macro to `crates/orq-cli/src`, it writes `say` or `show` instead.
- The commit hook runs this item's locked tests. A failure in another file that passes when that file runs alone (fact 8) is reported in the PR notes; the GREEN never uses `--no-verify` and never edits that file. CI's full run decides.
- Live check: none needed. The change is local writes to the process's own streams, with no outside system. The cases run the real binary with real pipes.

## Frozen interface

The tests call only the binary. Its commands, flags, texts and exit codes stay exactly as on main; this item adds the closed-stream outcomes of the table under Behavior. The tests also read `crates/orq-cli/src/main.rs` and `crates/orq-cli/src/pending.rs`. These six lines of `main.rs`, as `cargo fmt` writes them, are frozen exactly; they come right after the two `//!` lines:

```rust
#![forbid(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    reason = "write through say or show, which ignore a failed write (item 063)"
)]
```

Named for the review, not locked: the GREEN adds these two private functions to `crates/orq-cli/src/main.rs`. No test calls them, so their names and bodies are free; a different name is a review note, not a wrong test. Their doc comments must not contain any of the texts criterion 11 scans for.

```rust
/// Writes `text` and a newline to stderr. A failed write, such as a closed pipe, is ignored:
/// the command keeps its own exit code (item 063; spec-06 point 1).
fn say(text: impl std::fmt::Display);

/// Writes `text` and a newline to stdout under its lock and flushes it. A failed write is
/// ignored, as item 019 does for `orq report` (item 063).
fn show(text: impl std::fmt::Display);
```

Texts the tests compare, unchanged from main:
- `orq: usage: orq run <project> <item> [--dry-run] | orq --version`
- `orq: usage: orq report <project> [<item>] [--json]`
- `orq refused: queue file <file> cannot be read` (the first of three lines)

## Acceptance criteria (countable)

All in one new file, `crates/orq-cli/tests/closed_streams.rs`. Criteria 1 to 11 are each one `#[test]` function, with the name given. Criterion 12 has no test: the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured at 7e3ea91 and e3ed115, facts 8, 14 and 15); "control" marks a case that passes before and after.

Helpers (new; `Temp`, `quoted` and `fixture` are copied from `run_dry_run.rs`, with the folder prefix `item063-`; keep only what the file uses, since clippy runs with `-D warnings`):
- `static SPAWN: std::sync::Mutex<()>`. Every spawn in this file holds it from before its `pipe()` calls until `spawn()` returns (for criterion 10, around `.output()`), so no other case of this file starts a child while a reader end lacks close-on-exec (fact 13). Take it with `lock().unwrap_or_else(|e| e.into_inner())`, so one failed case does not fail the others.
- `closed() -> Stdio`: `let (reader, writer) = std::io::pipe().unwrap(); drop(reader); Stdio::from(writer)`. A fresh pipe for each stream: for "both", `closed()` is called once for stderr and once for stdout.
- `command(temp, args, env) -> Command`: `Command::new(env!("CARGO_BIN_EXE_orq"))` with `args`, `.current_dir(&temp.root)`, `PATH` set to `<root>/bin:/usr/bin:/bin`, `TMPDIR` set to `<root>/tmp` (created), `env_remove` of `ORQ_SESSION`, `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` and of every variable whose name starts with `GH_` or `GITHUB_`, stdin `Stdio::null()`, then each `(key, value)` of `env` set.
- `code(temp, which, args, env) -> Option<i32>`: under `SPAWN`, `command(…)` with the closed stream(s) named by `which` (stderr, stdout, or both) and the other stream `Stdio::null()`, then `.spawn()`; the lock is released, then `.wait().unwrap().code()` is returned.
- `each(temp, which, cases: &[(&[&str], i32)])`: for each case, `assert_eq!(code(temp, which, args, &[]), Some(want), "{args:?}")`.
- `shipcraft_project(temp) -> String`: writes `<root>/p/.shipcraft.toml` (fixture `shipcraft.toml`) and `<root>/p/docs/items/item-002-rounds-and-sha.md` (fixture of that name), and `<root>/bin/shipcraft`, mode 755: `#!/bin/sh`, then `/bin/cat <the status.txt fixture's path, written with quoted()>`, then `exit 0`. Returns `<root>/p`.

`none` is the string of `<root>/none` and `nofile` the string of `<root>/nofile`; neither exists. Below, `none` and `nofile` are those variables, and a flag such as `&format!("--queue={nofile}")` is built from them; a string in quotes is a literal.

1. `report_refusal_keeps_exit_one_with_closed_stderr` (escape D10). Stderr closed: `["report", none]` and `["report", none, "--json"]` each exit 1. Fails at the base.
2. `report_usage_keeps_exit_two_with_closed_stderr` (escape D10). Stderr closed: `["report"]`, `["report", "--bogus"]` and `["report", "a", "b", "c"]` each exit 2. Fails at the base.
3. `top_level_and_run_usage_keep_exit_two_with_closed_stderr`. Stderr closed: `[]`, `["bogus"]`, `["run"]` and `["run", "--dry-run"]` each exit 2. Fails at the base.
4. `run_refusals_keep_exit_one_with_closed_stderr`. Stderr closed: `["run", none, "002", "--dry-run"]`, `["run", none, "002", &format!("--queue={nofile}")]`, `["run", none, "002", "--notify=/nonexistent/notify"]` (a literal) and `["run", none, "002", "--draft"]` (the `--draft` refusal; `none` has no `.shipcraft.toml`, fact 14) each exit 1. Fails at the base.
5. `run_refusal_after_the_watcher_keeps_exit_one_with_closed_stderr` (control, boundary of 4). Stderr closed: `["run", none, "002"]` (no `--dry-run`; the refusal goes out through `finish`) exits 1.
6. `status_and_pending_keep_exit_codes_with_closed_stderr`. Stderr closed: `["status"]` exits 2, `["status", nofile]` 1, `["pending"]` 2, `["pending", nofile]` 1. Fails at the base.
7. `queue_keeps_exit_codes_with_closed_stderr`. Stderr closed: `["queue"]` exits 2 and `["queue", nofile]` exits 1. Then `code(&temp, stderr, &["queue", nofile], &[("ORQ_SESSION", "963")])` is `Some(1)` (the session refusal). Fails at the base.
8. `version_and_plan_keep_exit_zero_with_closed_stdout`. With `shipcraft_project(&temp)`, stdout closed: `["--version"]` and `["run", <root>/p, "002", "--dry-run"]` each exit 0. Fails at the base.
9. `both_streams_closed_keep_exit_codes` (boundary of 1 to 8). With `shipcraft_project(&temp)`, stdout and stderr both closed: `["--version"]` exits 0, `["run", <root>/p, "002", "--dry-run"]` 0, `["report", none]` 1 and `["bogus"]` 2. Fails at the base.
10. `open_streams_keep_texts` (control, boundary of 1 to 9). `command(…).output()` under `SPAWN`, streams open:
    - `["report"]`: exit 2, stdout empty, stderr exactly `orq: usage: orq report <project> [<item>] [--json]\n`;
    - `[]`: exit 2, stdout empty, stderr exactly `orq: usage: orq run <project> <item> [--dry-run] | orq --version\n`;
    - `["--version"]`: exit 0, stderr empty, stdout one line that starts with `orq ` and ends with `\n`;
    - `["queue", nofile]`: exit 1, stdout empty, stderr three lines ending with `\n`, the first exactly `orq refused: queue file <nofile> cannot be read` with `<nofile>` the value of `nofile`.
11. `print_macros_are_forbidden_in_the_binary`. With `main = include_str!("../src/main.rs")` and `pending = include_str!("../src/pending.rs")`:
    - the first line of `main` that does not start with `//` is the first line of the six-line block of the Frozen interface, and that line and the five after it equal the block, line for line;
    - `main` contains the block (its six lines joined with `\n`) exactly once;
    - neither `main` nor `pending` contains `println!(`, `print!(`, `eprintln!(`, `eprint!(` or `dbg!(`.
    Fails at the base.

### Docs and lint (no test; the orchestrating session checks)

12. (a) Before the docs commit, on a build of main's head (`<pre-fix sha>`): the record's reproduction prints exactly its "Observed at the pre-fix sha" block. If it does not, nothing is committed (Docs). (b) On the PR's head, each of these holds:
    - `test -f docs/escapes/D10-poc057.md` succeeds, and the file equals, byte for byte, its block under Behavior with `<pre-fix sha>` filled in.
    - `grep -c '^| \[D10-poc057\]' docs/escapes/README.md` prints 1, and that row was the table's last row on the docs commit.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/D10-poc057.md` prints nothing.
    - `grep -c 'D10-poc057' docs/specs/spec-06-environment-contract.md` prints 3 (the intro, the table row and point 1), and ``grep -cF 'printed with `say` (item 063)' docs/items/item-057-argv-utf8.md`` prints 1.
    - `git merge-base --is-ancestor <pre-fix sha> <the RED commit>` succeeds.
    - `grep -rnE 'e?print(ln)?!\(|dbg!\(' crates/orq-cli/src` prints nothing, and `cargo clippy --workspace --all-targets --locked -- -D warnings` passes.
    - No `clippy.toml` is added or changed by the PR (`git diff --name-only <base>...HEAD | grep -c clippy.toml` prints 0).

    A mismatch in the docs does not reopen the GREEN. The orchestrating session fixes it on main as a docs-only commit (AGENTS.md's mechanical lane) and the PR notes it.

### Locked cases the change could affect

None changes, and none is expected to fail (fact 15: the whole `orq-cli` suite passed on the fixed build at e3ed115):
- Every locked case that compares a usage line or a refusal on stderr: `report.rs` (`report_argument_errors_use_report_usage_without_writes`, `other_commands_keep_existing_usage`, `unknown_item_and_non_repository_refuse`, `missing_journal_refuses_without_creating_it`), `run_dry_run.rs`, `run_file_project.rs` (item 056: it compares the `--dry-run` refusal of main.rs:1002), `short_flags.rs`, `status.rs`, `pending.rs`, `queue.rs` and the `run_*` files. `say` writes the same bytes as `eprintln!`.
- Every locked case that reads stdout: the `--dry-run` plan (`run_dry_run.rs`) and `--version`. `show` writes the same bytes as `println!`, and flushes.
- The 8 locked `orq-cli` test files with an `eprintln!` (fact 4): the attribute is in the binary crate only, so they compile and lint as today.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) loads every `docs/items/*.md`, this file among them: its `Area:` line names valid areas and its `Fixes release:` line a well-formed tag. Whether the tag exists is checked when `orq run` starts the RED (item 040).
- `orq-arch`'s blueprint case: no crate and no dependency is added.

Which case is which rule's boundary (red.md's "two cases per rule"): "a usage error keeps exit 2 on a closed stderr" has criterion 2 as its ordinary case and 3 as its boundary (another command, a flag-only `run`). "A refusal keeps exit 1 on a closed stderr" has 1 as its ordinary case and 4, 6 and 7 as boundaries (other commands, the `--json` form, `--draft`, the session refusal), with 5 as the control for the path that already works. "A failed stdout write keeps exit 0" has 8, with 9 as the boundary for both streams. "The texts do not change" has 10. "The ban stays" has 11, for the sites no other case runs too.

## Expected size

11 new test cases (criteria 1 to 11, one function each), at most 12. No locked case changes. Nine fail at the base; two are controls (5 and 10).

Lines, predicted:
- product code: about 100 changed lines in `main.rs` (51 added and 44 removed measured after `cargo fmt`, plus 4 for the six-line attribute) and 4 in `pending.rs`, for all criteria; at 1.44x, about 150;
- tests: about 320 lines in `closed_streams.rs` after `cargo fmt`, helpers included: criteria 1 to 3 and 6 to 7 about 20 each, 4 about 22, 8 and 9 about 15 each, 10 about 35, 11 about 15, helpers about 120 (`SPAWN`, `quoted` and the `GH_*` removal added to the measured 110);
- docs, in the docs commit before the RED, not in the PR's product lines: about 105 lines in the record, 1 or 2 in the README, 2 in spec-06 and 3 in item 057.

About 425 lines in the PR, about 610 at 1.44x, under the 1,000-line split rule. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
