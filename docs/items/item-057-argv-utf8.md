# Item 057: a non-UTF-8 argument gets usage or a refusal, never a panic (0.2 Flow)

Area: argv, cli

Fixes release: shipcraft-orchestrator-v0.1.0

A fix of shipped behavior, and the third recorded escape (E3). Every `orq` command panics and exits 101 when one of its arguments is not UTF-8, because `main` reads them with `std::env::args()`. Spec-04 knows only exit codes 0, 1, 2 and 128 + n. Spec-06 point 1 decides the rule, and this item enforces it: a command word or a flag that is not UTF-8 is usage (exit 2), a value that is not UTF-8 is refused in three lines (exit 1), and `std::env::args` is banned in the workspace through clippy. It also records the escape in `docs/escapes/`, with its reproduction and its pre-fix sha, so the fix can later be reverted on a copy to score review and test methods against a real defect.

Status: draft by Claude for the RED. Victor accepted every recommended default of the environment contract on 2026-12-09 (spec-06), approved the defect-prevention work with the escapes as its step 0, and delegated the delivery of the 0.2 items autonomously (item 049's Status). So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the refusal text that spec-06 leaves to this item is frozen here (Frozen interface): `orq refused: argument <shown> is not UTF-8`, one Why and one Next line. `<shown>` is the whole argument as `OsStr::to_string_lossy` gives it: each invalid byte sequence becomes one U+FFFD (a lone 0xFF is one U+FFFD).
- choice 2: decoding comes first. orq decodes every argument before the command reads any of them, left to right, and the first argument that is not UTF-8 decides. So a non-UTF-8 value is refused even when the same command line has another usage error (`orq run p<FF>` with no item, `orq status a b<FF>`).
- choice 3: spec-06's open reading of point 1 is confirmed as written. A flag whose name is not UTF-8 is usage. A flag whose value is not UTF-8 is refused only for the two path flags of `orq run`, `--queue=` and `--notify=`; every other flag (`--ci-cap=`, `--review-cap=`, `--merge-wait=`, an unknown flag, and any flag of another command) is that command's usage. A non-UTF-8 `<item>` with `--queue` is refused before spec-04's item-id usage check.
- choice 4: the ban is a new `clippy.toml` at the workspace root with one `disallowed-methods` entry for `std::env::args`. It lands in the GREEN commit, since clippy fails with it while `main.rs` still calls `std::env::args`.
- choice 5: the rule covers every command that takes arguments: `run`, `report`, `status`, `queue` and `pending` (item 053). Spec-06's criterion 1 lists four; `pending` reads its argv the same way and panics the same way (fact 1). An unknown command and `--version` take no values, so any later non-UTF-8 argument is usage. The program name (argv[0]) is never decoded.
- choice 6: the `Fixes release:` line names `shipcraft-orchestrator-v0.1.0`. `git blame` on the `std::env::args()` line of `main` gives b1cdc6c (#8), the commit that added it, and `git tag --contains b1cdc6c` lists `shipcraft-orchestrator-v0.1.0` first. No `Reported at:` line: the escape record gives the recheck date (2026-12-09), not the time of the first report.
- choice 7: `Area: argv, cli`. `argv` names this item's topic, and no other item names it. `cli` is there because the GREEN edits `main` in `crates/orq-cli/src/main.rs`, as almost every item that edits that file names it (item 054 choice 13: "So the queue keeps this item apart from any other item that edits `main.rs`"). The line overlaps no other escape item by name (055 `signal`, 056 `shipcraft`). It serializes this item with item 054 (`report, shipcraft, cli`) and with any later item that names `cli`. `valid_area` accepts both names.
- choice 8: the record and the README row are written by the GREEN in its one commit, as item 056 asked. `docs/escapes/README.md` is on main since dfec887, so the GREEN adds its row there. Item 056's GREEN left its record out, and dfec887 added it afterwards as criterion 11 of item 056 allowed; criterion 13 below checks the record and the row before the merge, so the same gap is caught earlier.

The file is `docs/items/item-057-argv-utf8.md`, so the branch is `item/057-argv-utf8`. Run it with plain `orq run` (or a queue entry without `--draft`): the draft trial was reverted at faaf0a8.

Sources. AGENTS.md (the `--fix` rule; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), spec-04 (exit codes 0, 1, 2 and 128 + n; three-line refusals; the `--queue` item-id rule), spec-05, spec-06 (point 1 and its criteria 1 and 2, which this item enforces; the open readings it asks items to confirm), ADR-005 (one toolchain, lint and release flow). Item 003 (choice 9: exit 2 is usage only; "a missing argument, an unknown command or an unknown flag prints a line starting `orq: usage:`"; every argument starting with `-` is a flag; criteria 24 and 26), item 025 (a non-UTF-8 session dir is refused), item 020 (structure), item 040 (the `Fixes release:` line), item 023 (the `Area:` line, through `valid_area`), item 054 (choice 13, the `cli` area), item 056 (the shape of an escape item; `docs/escapes/`). The usage lines of items 019, 026, 028, 030 and 053 are taken from spec-04 and the code. The roadmap, the PRD, specs 01 to 03 and the other ADRs were searched and say nothing about argv decoding, exit 101 or clippy configuration. The escape record pr8-65711026657a-F1, the escapes README and the contract draft's point 1, in the owner's notes. Code read on main dfec887 (`main.rs`, `pending.rs` and `orq-core`'s `lib.rs` are unchanged since 7e3ea91; line numbers there; the brackets give a39c229's line for `main` and the `args` line only): `crates/orq-cli/src/main.rs` (`USAGE` and the command usage lines 41 to 47, `usage` 567, `cap_value` 573, `wait_value` 581, `run` 815 and its flag loop, `report` 1011, `report_json` 1247, `main` 1259 [1225], the `std::env::args()` line 1260 [1226], `status` 1277, `queue` 1480), `crates/orq-cli/src/pending.rs` (`PENDING_USAGE` 16, `pending` 33, `usage` 73), `crates/orq-core/src/lib.rs` (`Refusal::new` 293, `one_line` 330), `crates/orq-adapter-item-files/src/lib.rs` (`valid_area`), `crates/orq-arch/tests/blueprint.rs` (`repo_root`), and the locked tests named under "Locked cases the change could affect".

## Discovery card

- Problem:
  - `orq <FF>`, `orq run proj<FF> 002 --dry-run`, `orq status q<FF>.toml`, `orq queue …`, `orq report …` and `orq pending …` (`<FF>` is the byte 0xFF) each print a Rust panic and exit 101. So does any command run through a program name that is not UTF-8. No usage line and no refusal: the person sees an internal error.
  - Spec-04 allows 0, 1, 2 and 128 + n only. A wrapper or `orq queue` that reads exit codes gets a code it does not know.
  - On macOS, APFS will not create a non-UTF-8 name, so the only way in is an argument that is typed or generated by a script. On Linux such a name can exist on disk.
  - The defect passed RED, GREEN and review of PR #8 and was found later by a probe. Nothing records it in the repository, so it cannot serve as a benchmark.
- Success signal:
  - `orq <FF>` prints `orq: usage: orq run <project> <item> [--dry-run] | orq --version` and exits 2.
  - `orq run proj<FF> 002 --dry-run` prints exactly the three lines `orq refused: argument proj� is not UTF-8`, the Why and the Next of the Frozen interface, nothing on stdout, exit 1. The same for `status`, `queue`, `report` and `pending`.
  - `orq run proj 002 --ci-cap=<FF>` is usage (exit 2); `orq run proj 002 --queue=q<FF>.toml` is refused (exit 1).
  - No case prints `panicked` or exits 101, and no fake program runs.
  - `clippy.toml` bans `std::env::args`, the ban fires on a call, and the workspace's clippy run passes.
  - `docs/escapes/pr8-65711026657a-F1.md` exists with the reproduction, the pre-fix sha and no local path, and `docs/escapes/README.md` has its row.
- Out of this item:
  - carrying paths as `OsString` end to end (spec-06's option C, out of scope);
  - a stderr whose reader is gone (Limits);
  - point 6's other path templates;
  - the other escapes (E1, E2, E4 to E8) and their records;
  - the notes repository's tables (the orchestrating session updates them after the merge).
- Process:
  - This item is delivered by `orq run`. orq reads the `Fixes release:` line and runs `shipcraft red --fix --fixes-release shipcraft-orchestrator-v0.1.0` (item 040). If the RED session locks the RED itself, it runs that exact command.
  - No stub is needed: the tests drive the binary and read `clippy.toml`. The RED commit holds the two new test files and the lock, `test: RED for item 057`. The RED uses exactly the two file names and the twelve function names under Acceptance criteria; if it cannot, it stops and reports. Before `shipcraft red`, the RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`. The RED does not add `clippy.toml` (choice 4), adds no stub or `pub` item, and writes no test that reads `docs/`.
  - The GREEN changes `main` in `crates/orq-cli/src/main.rs` and adds the decoding below `main` (or in a new file under `crates/orq-cli/src/`), adds `clippy.toml` exactly as under Behavior, writes the record and the README row (choice 8), runs `cargo fmt` and clippy, and makes one commit. It does not edit `crates/orq-cli/src/pending.rs` (area `pending`); the hint under Behavior reaches `PENDING_USAGE` without it.
  - Before the merge, the orchestrating session runs criterion 13's commands.

## Measured for this item

Checked on 2026-12-09 on macOS (Darwin 27.2.0) with the pinned toolchain 1.99.1, in throwaway `mktemp -d` folders (the session's scratch folder or the system temp folder), deleted afterwards. orq was built from `git archive` copies of a39c229 and of main 7e3ea91 into a separate target folder, with `--offline --locked`. The fixed build was the 7e3ea91 copy with a prototype of choices 1 to 5, after `cargo fmt`. Nothing ran in the real checkout. No real agent, `shipcraft` or `gh` ran.

1. Before the fix, each of these exits 101 with `panicked at …/library/std/src/env.rs:878:51` and ``called `Result::unwrap()` on an `Err` value: "<argument with \xFF>"`` on stderr and nothing on stdout: `orq <FF>`, `orq r<FF>n proj 002`, `orq --version <FF>`, `orq run p<FF> 002`, `orq run proj 0<FF>02 --dry-run`, `orq run proj 002 --ci-cap=<FF>`, `--review-cap=<FF>`, `--notify=n<FF>`, `orq run p<FF> 0<FF>2`, `orq run a<CR>b<FF> 002`, `orq status q<FF>`, `orq queue q<FF>`, `orq report p<FF>`, `orq report proj<FF> --json`, and at 7e3ea91 `orq pending q<FF>` (`pending` came with item 053, after a39c229; there `orq pending q<FF>` panics too, as an unknown command). The panic line also holds the thread id and the toolchain's `/rustc/<hash>/` path. Run at 7e3ea91: `orq <FF>`, `orq --version <FF>`, `orq run p<FF> 002`, `orq run proj 002 --ci-cap=<FF>`, `orq status q<FF>`, `orq queue q<FF>`, `orq report p<FF>`, `orq pending q<FF>`. Run at a39c229: `orq <FF>`, `orq r<FF>n proj 002`, `orq run proj<FF> 002 --dry-run`, `orq run proj 002 --review-cap=<FF>`, `--notify=n<FF>`, `orq run p<FF> 0<FF>2`, `orq run a<CR>b<FF> 002`, `orq status q<FF>.toml`, `orq report proj<FF> --json`, `orq pending q<FF>`. The rest (`orq run proj 0<FF>02 --dry-run` among them) follows from the root cause: `main` panics before it looks at any argument.
2. A program name that is not UTF-8 panics too. At a39c229, `orq bogus` run with argv[0] `orq<FF>` (bash `exec -a`) exits 101 with `"orq\xFF"` in the panic line: `std::env::args().skip(1)` still decodes the item it skips.
3. `std::env::args` is called once in the workspace, in `main` (`crates/orq-cli/src/main.rs` 1260 on main, 1226 at a39c229). No file under `crates/*/tests` calls it. `git log -S'std::env::args()'` on that file lists b1cdc6c only. b1cdc6c is PR #8, squashed; `git tag --contains b1cdc6c` lists `shipcraft-orchestrator-v0.1.0` first.
4. Every command's own parser runs after `main` builds `Vec<String>`. `run`, `report`, `status`, `queue` and `pending` each take `&[String]`. Each returns its own usage inside its flag loop, at the first argument that starts with `-` and that it does not accept, before any read or program start: `run` the general `USAGE`, the others `REPORT_USAGE`, `STATUS_USAGE`, `QUEUE_USAGE` and `PENDING_USAGE`. `run`'s value flags are `--ci-cap=`, `--review-cap=`, `--merge-wait=`, `--notify=` and `--queue=`; `cap_value` accepts one digit 1 to 5 and `wait_value` ASCII digits only, so a value holding U+FFFD is usage. This was read from the code, not run.
5. The prototype: a private `decode(Vec<OsString>) -> Result<Vec<String>, ExitCode>` in `main.rs` that `main` calls on `std::env::args_os().skip(1)`, `pending::usage` made `pub(crate)`, and the `clippy.toml` under Behavior. 53 lines added and 1 removed in `main.rs`, 1 changed in `pending.rs`, 4 in `clippy.toml`. (The item no longer asks for the `pending.rs` change: the hint under Behavior avoids it. That form was not prototyped.) With the prototype, after `cargo fmt`:
   - `orq <FF>`, `orq r<FF>n proj 002`, `orq bogus x<FF>` and `orq --version <FF>` print the general usage line, exit 2.
   - `orq run proj<FF> 002 --dry-run`, `orq run p<FF> 002`, `orq run proj 0<FF>02`, `orq run proj 0<FF>2 --queue=<tmp>/q.toml`, `orq run proj 002 --queue=q<FF>`, `orq run proj 002 --notify=/n<FF>`, `orq run proj 002 --notify=n<FF>`, `orq status q<FF>.toml`, `orq queue q<FF>.toml`, `orq queue --once q<FF>.toml`, `orq report proj<FF>`, `orq report proj 0<FF>2`, `orq report proj<FF> --json` and `orq pending q<FF>` print the three refusal lines of the Frozen interface, exit 1, nothing on stdout.
   - `orq run proj 002` with `--ci-cap=<FF>`, `--review-cap=<FF>`, `--merge-wait=<FF>`, `--dry<FF>`, `--not<FF>ify=/x` or `-<FF>` prints the general usage line, exit 2. `orq status --queue=q<FF>` and `orq status --json<FF> q` print `STATUS_USAGE`, `orq report --x<FF> p` `REPORT_USAGE`, `orq queue --once<FF> q` `QUEUE_USAGE`, `orq pending --js<FF>on q` `PENDING_USAGE`, each exit 2.
   - Order: `orq run p<FF>`, `orq status a b<FF>` and `orq run --bogus p<FF> 002` are refused, exit 1. `orq run --dry<FF> p<FF> 002` is usage, exit 2. `orq run p<FF> 0<FF>2` names `p�`.
   - `orq run a<LF>b<FF> 002` and `orq run a<CR>b<FF> 002` give `orq refused: argument a b� is not UTF-8` and the same Why and Next: `Refusal::new` already folds line breaks, so the text stays three lines.
   - The UTF-8 controls are unchanged: `orq bogus` and `orq run proj x/y.md --queue=<tmp>/q.toml` are usage (exit 2); `orq status q.toml` (missing) gives `orq refused: queue file q.toml cannot be read` (exit 1).
   - The working folder of every run held only the two files the shell wrote: `orq queue` created no `<file>.orq`.
6. With `clippy.toml` and the unfixed `main.rs`, `cargo clippy --workspace --all-targets --locked -- -D warnings` fails with ``error: use of a disallowed method `std::env::args` `` at the `main` line, for the bin and the bin's test target (clippy finds `clippy.toml` from each crate's folder upward, and `disallowed_methods` is in `clippy::all`, which the workspace sets to warn). With the fixed `main.rs` it passes. `Cargo.toml`'s `[workspace.lints.clippy]` holds only `all` and `bool_assert_comparison`.
7. With the prototype, these locked test files pass in full: `orq-cli`'s `run_dry_run.rs` (13 cases), `short_flags.rs` (8), `report.rs` (7), `status.rs` (5), `queue.rs` (13), `pending.rs` (2) and `run_queue.rs` (14). They hold every locked usage case (fact 8). The full suite was not run: decoding returns the same `Vec<String>` as `std::env::args()` whenever every argument is UTF-8, so no other path changes.
8. The locked usage cases: `run_dry_run.rs` `incomplete_unknown_command_and_unknown_flag_are_usage_errors` and `version_keeps_the_existing_product_version`; `short_flags.rs` `short_and_lone_dash_flags_are_usage_errors_without_running_shipcraft`; `report.rs` `report_argument_errors_use_report_usage_without_writes` and `other_commands_keep_existing_usage`; `status.rs` `status_has_its_own_usage_and_duplicate_json_is_accepted`; `queue.rs` `usage_is_queue_specific_repeated_once_is_allowed_and_other_usage_is_unchanged`; `pending.rs` `usage_and_repeated_json_flag`; `run_queue.rs` `usage_rejects_empty_duplicate_and_non_id_queue_arguments_even_for_dry_run`. All use UTF-8 argv only. No locked test passes a non-UTF-8 argument, sets argv[0], or names `clippy.toml`.
9. The record's reproduction script, exactly as written under Behavior, was run with a relative binary path and with `RUST_BACKTRACE=1` exported in the calling shell, against a build of a `git archive` copy of a39c229. It printed exactly the block under "Observed at the pre-fix sha".
10. `argv` and `cli` are valid area names under item 023's rules (1 to 40 of `a`-`z`, `0`-`9`, `-`, `_`, starting with a letter or digit). `orq-arch` already has `toml = "0.8"` as a dev-dependency, and its `blueprint.rs` finds the repository root as `CARGO_MANIFEST_DIR/../..`. `orq-cli` has no `toml` dependency.

## Choices

1. The refusal text, and `<shown>` as the whole argument, lossy.
   - Spec-06 leaves the text to this item. The escape record's sketch named the argument, the UTF-8 files and a rename; the frozen text keeps those three.
   - The whole argument, not only its value, so `--queue=q�.toml` shows which flag it was. One template for all five commands, so no command needs its own text.
   - `to_string_lossy` is the standard lossy form. The refusal is built with `Refusal::new`, which the CLI already uses and which folds line breaks, so an argument with a line break still gives three lines (fact 5). Control characters other than line breaks are printed as they are; item 025 drops them for a path it records, but this text is printed once and never stored.
2. Decoding first, before each command's own parser.
   - It is one place in `main`, and no command handler changes: they keep `&[String]`. The escape's fix sketch says the same.
   - Spec-06 already puts a non-UTF-8 `<item>` before spec-04's item-id usage check. Doing it for every check keeps one rule instead of a per-command order.
   - The cost: a command line with both a non-UTF-8 value and another usage error gets the refusal first, and the usage line only after the person fixes the value. That is acceptable for a case APFS cannot even produce from a file name.
3. Flag or value, by the argument's bytes.
   - An argument whose first byte is `-` is a flag, as item 003 says for UTF-8. Its name is the bytes before the first `=`.
   - The refusal is for values that name something: a path or an id. `--queue=` and `--notify=` take paths, so their non-UTF-8 values are refused. `--ci-cap=`, `--review-cap=` and `--merge-wait=` take numbers, and spec-06 sends a bad numeric value to usage, as `cap_value` and `wait_value` do today.
   - A path flag with no `=`, a name that only starts with `--queue` (`--queued=`), or a non-UTF-8 name is not a path flag: usage.
   - `--notify=n<FF>` (relative) is refused, though `--notify=n` (UTF-8, relative) is usage. That follows choice 2: decoding comes before the flag's own checks.
4. `clippy.toml`, not a test that scans the sources.
   - Spec-06 names clippy's `disallowed-methods`. The CI `lint` job and AGENTS.md's rule run clippy with `-D warnings` on every PR, so the ban holds on every change (fact 6).
   - This is the first `clippy.toml`. Lint levels stay in `[workspace.lints]` in `Cargo.toml`, except the crate-root attributes of item 063 (in `orq-cli`) and item 075 (in every product crate root), which `[lints] workspace = true` cannot express per crate or keep out of tests; `clippy.toml` holds only the lint configuration Cargo's lints table cannot express. That keeps ADR-005's one lint flow. Its `reason` states the fix. `architecture/blueprint.toml` does not change.
   - The test (criterion 12) checks that the ban is configured and that no workspace lint level turns it off. It parses the files with `toml`, in `orq-arch`, the crate whose tests enforce repository rules and already depends on `toml` (fact 10). Criterion 13 checks that the ban fires.
5. `pending`, an unknown command and `--version` are covered. `pending` exists since item 053 and reads its argv the same way (fact 4). An unknown command and `--version` take no values, so nothing in them can be refused; any non-UTF-8 argument after them is usage, as a UTF-8 one is today. argv[0] is skipped before decoding, so a program name that is not UTF-8 changes nothing (fact 2).
6. The record names the pre-fix sha a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08, where the escape was rechecked and where the reproduction ran (fact 9). The defect is the same on main after item 053 (fact 1). The fix's sha is not in the record: the GREEN cannot know it.
7. The repository is public. The record has no local path, user name or session folder: the build uses `mktemp -d` and `git archive`, the script makes its own folder with `mktemp -d`, and its `sed` drops the thread id and the toolchain hash from the panic line. The script clears `RUST_BACKTRACE`, so the panic text does not depend on the reader's shell.
8. The CLI cases run the real binary from a fresh folder, with `PATH` set to `<root>/bin:/usr/bin:/bin`, fakes named `shipcraft`, `git`, `gh`, `codex` and `claude` in `<root>/bin`, and the git and session variables removed. With the fix every case ends before any program starts. If a later change reordered that, a case fails by name instead of reaching a real program or the real repository (the hook runs these tests inside a commit, with `GIT_DIR` set).

## Behavior

### Decoding the arguments (`orq-cli`, `main`)

`main` reads `std::env::args_os()`, skips the program name without decoding it, and decodes the rest before it dispatches. Left to right, the first argument that is not UTF-8 decides; when all are UTF-8, the `Vec<String>` is the same as today and dispatch does not change.

| The first argument that is not UTF-8 | Result |
|---|---|
| the command word | `USAGE`, exit 2 |
| any later argument, when the command word is not `run`, `report`, `status`, `queue` or `pending` (`--version` and unknown words included) | `USAGE`, exit 2 |
| a later argument whose first byte is `-`, for `run`, unless its name before the first `=` is exactly `--queue` or `--notify` (UTF-8) | `USAGE`, exit 2 |
| a later argument whose first byte is `-`, for `report`, `status`, `queue` or `pending` | that command's usage line (`REPORT_USAGE`, `STATUS_USAGE`, `QUEUE_USAGE`, `PENDING_USAGE`), exit 2 |
| `--queue=<value>` or `--notify=<value>` for `run`, whose name before the first `=` is UTF-8 | the refusal, exit 1 |
| any other later argument (a project, an item, a queue file) | the refusal, exit 1 |

- The refusal is the three lines of the Frozen interface on stderr, nothing on stdout. Usage is the one line on stderr, nothing on stdout.
- Both end orq before any file is read, any program starts or any signal handler is installed. `orq queue` creates no `<file>.orq`, and the `ORQ_SESSION` check of `orq queue` is not reached.
- The program name (argv[0]) is never decoded or read: a program name that is not UTF-8 changes nothing.
- orq never exits 101 on any argv, as long as stderr can be written (Limits).

A hint, not binding (the form is the GREEN's choice, the table is not): the usage rows need no table of usage lines in `main`. When the first non-UTF-8 argument is the command word or a flag that is not `run`'s `--queue=`/`--notify=`, `main` can dispatch as today with every argument converted by `to_string_lossy`. Each parser then rejects the flag (its name or value now holds U+FFFD) with its own usage line inside its flag loop, before any read (fact 4). So `pending.rs` stays as it is, and each usage line keeps one owner. Only the refusal rows need code of their own.

### The ban (`clippy.toml`, new, at the workspace root)

The GREEN writes it with exactly this text:

```toml
# Item 057 (spec-06 point 1): `std::env::args` panics on an argument that is not UTF-8.
disallowed-methods = [
    { path = "std::env::args", reason = "it panics on an argument that is not UTF-8; read std::env::args_os and decode each argument (spec-06 point 1)" },
]
```

### Docs (in the GREEN commit)

The GREEN writes `docs/escapes/pr8-65711026657a-F1.md` with the text below, between the outer four-backtick fences, without the fences.

The GREEN adds this row as the last row of the table in `docs/escapes/README.md` and changes nothing else in it:

```text
| [pr8-65711026657a-F1](pr8-65711026657a-F1.md): a non-UTF-8 argument makes orq panic (exit 101) | a39c229a5727 | 65711026657a | 519d5208829d | crash | shipcraft-orchestrator-v0.1.0 | item 057 |
```

It changes nothing else under `docs/`.

`docs/escapes/pr8-65711026657a-F1.md`:

````markdown
# pr8-65711026657a-F1: a non-UTF-8 argument makes orq panic (exit 101)

- Found by: a probe of PR #8 (`orq run --dry-run`), at its head 65711026657a (finding F1). It still reproduced at the PR's final head 519d5208829d.
- Pre-fix sha: a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 (main, rechecked on 2026-12-09).
- Shipped in: shipcraft-orchestrator-v0.1.0 (PR #8, squashed as b1cdc6c).
- Fixed by: item 057 (`docs/items/item-057-argv-utf8.md`).
- Severity: crash. Every command panics before it reads its arguments, with no usage line and no refusal.
- Class: command line, argument decoding.

## Rule

Spec-04: the exit codes are 0, 1 (refused), 2 (usage) and 128 + n. Spec-06, point 1: orq never exits 101; a command word or a flag that is not UTF-8 is usage, and a value that is not UTF-8 (a project path, a queue file, an item id, a path given to `--queue` or `--notify`) is refused in three lines.

## Reproduction

Build `orq` at the pre-fix sha in a throwaway copy, so your checkout, its git folder and its target folder stay as they are. From your clone of the repository:

```sh
B=$(mktemp -d)
mkdir "$B/pre"
git archive a39c229a5727f1f4ba4aa7b54c2a1cbb35761d08 | tar -x -C "$B/pre"
(cd "$B/pre" && CARGO_TARGET_DIR="$B/target" cargo build --locked -p orq-cli)
```

The toolchain is the one `rust-toolchain.toml` pins (1.99.1). The first build needs crates.io; with the registry already cached, add `--offline`. The binary is `$B/target/debug/orq`. Delete `$B` when you are done.

Then run this script with the binary's path, absolute or relative to the folder you run it from. It needs no project and no fake tool: orq panics before it reads anything. The script clears `RUST_BACKTRACE`, so the panic text matches the block below whatever your shell exports.

```sh
#!/bin/sh
# Usage: repro.sh <path to a built orq binary, absolute or relative to the current folder>
ORQ=${1:?usage: repro.sh <orq binary>}
case $ORQ in /*) ;; *) ORQ=$(pwd)/$ORQ ;; esac
[ -x "$ORQ" ] || { echo "repro: $ORQ is not an executable orq binary" >&2; exit 2; }
unset RUST_BACKTRACE RUST_LIB_BACKTRACE
T=$(mktemp -d); cd "$T" || exit 1
show() { "$ORQ" "$@" >out 2>err; code=$?; sed -e 's/ ([0-9]*) panicked/ panicked/' -e 's#at /rustc/[0-9a-f]*/#at /rustc/<hash>/#' err; echo "exit $code"; }
echo '--- control: an unknown command in UTF-8'
show bogus
echo '--- an unknown command that is not UTF-8'
show "$(printf '\377')"
echo '--- run, a project path that is not UTF-8'
show run "$(printf 'proj\377')" 002 --dry-run
echo '--- status, a queue file path that is not UTF-8'
show status "$(printf 'q\377.toml')"
cd / && rm -rf "$T"
```

## Observed at the pre-fix sha

```text
--- control: an unknown command in UTF-8
orq: usage: orq run <project> <item> [--dry-run] | orq --version
exit 2
--- an unknown command that is not UTF-8

thread 'main' panicked at /rustc/<hash>/library/std/src/env.rs:878:51:
called `Result::unwrap()` on an `Err` value: "\xFF"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
exit 101
--- run, a project path that is not UTF-8

thread 'main' panicked at /rustc/<hash>/library/std/src/env.rs:878:51:
called `Result::unwrap()` on an `Err` value: "proj\xFF"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
exit 101
--- status, a queue file path that is not UTF-8

thread 'main' panicked at /rustc/<hash>/library/std/src/env.rs:878:51:
called `Result::unwrap()` on an `Err` value: "q\xFF.toml"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
exit 101
```

`orq queue` and `orq report` panic the same way, and so does `orq pending`, which item 053 added later. A program name that is not UTF-8 panics too, whatever the arguments. The script's `sed` drops the thread id and the toolchain's hash from the panic line.

## Expected

No panic. The command word that is not UTF-8 gets the usage line and exit 2. The `run` and `status` cases get, with exit 1 and nothing on stdout:

```text
orq refused: argument proj� is not UTF-8
Why: orq reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8
Next: give that argument in UTF-8 (rename the file or folder if its name is not), then run orq again
```

For `status` the first line names `q�.toml`. `�` is U+FFFD, which stands for the byte 0xFF here.

## Root cause

`crates/orq-cli/src/main.rs` at the pre-fix sha, line 1226, in `fn main`: `let args: Vec<String> = std::env::args().skip(1).collect();`. `std::env::args()` panics as soon as it yields an argument that is not valid Unicode (`into_string().unwrap()` in std's `env.rs`), and `skip(1)` still decodes the program name it skips. That happens before any dispatch, so neither a usage line nor a refusal ever runs. It was the only `std::env::args` call in the workspace.

## Fix

`main` reads `std::env::args_os()`, skips the program name without decoding it, and decodes each argument before it dispatches. The first argument that is not UTF-8 decides: the command word, a flag name or a numeric flag value is usage (exit 2); a project, item, queue file, or a `--queue=` or `--notify=` value is refused in three lines (exit 1). The command handlers still take `&[String]`. A new `clippy.toml` bans `std::env::args` through `disallowed-methods`, so the class stays closed.

The tests are `crates/orq-cli/tests/argv_utf8.rs` and `crates/orq-arch/tests/clippy_bans.rs`.

## Reverting for a benchmark

On a copy of the repository, put back the pre-fix line in `main` (`let args: Vec<String> = std::env::args().skip(1).collect();`) in place of the decoding, or build the pre-fix sha directly. Then the eleven tests of `argv_utf8.rs` fail: each case exits 101. `clippy_toml_bans_std_env_args` still passes while `clippy.toml` stays; `cargo clippy` then fails at that line, which is the ban doing its job. The reproduction prints the observed text again.
````

## Limits and open points for later items (not tested here)

- Files this item shares with other items. `crates/orq-cli/src/main.rs` is also edited by item 054 (`report, shipcraft, cli`: `report_json`, just above `main`) and item 055 (`signal`: the watcher and the two progress closures). Item 054 shares `cli` with this item, so the queue runs the two one after the other. Item 055 shares no area name, so the queue may run it beside this item; 055 does not touch `main`, and the GREEN puts the decoding below `main` (or in a new file), so the edits sit apart. A textual conflict there is resolved by hand. `docs/escapes/README.md` gets one row from every escape item (055, 058 to 062); a conflict in its table is resolved by keeping both rows.
- `clippy.toml` is new, so no other item edits it. A later item that bans another method adds its entry to the same list.
- The decoding knows `run`'s two path flags (`--queue=`, `--notify=`). A later item that adds a path flag to `run` must add it there too; until it does, that flag's non-UTF-8 value is usage, not a refusal.
- The promise covers argv bytes. A stderr whose reader is gone is item 063's (D10-poc057). Item 055 covers a blocked stderr only after a signal.
- `std::env::vars` panics the same way on a variable that is not UTF-8. The workspace does not call it (only `vars_os` and `var_os`); banning it is a follow-up.
- Paths stay UTF-8 end to end (spec-06 option C is out of scope). A non-UTF-8 name that exists on a Linux disk cannot be given to orq; the refusal says to rename it.
- Usage problems on the same command line are reported only after the non-UTF-8 argument is fixed (choice 2).
- Control characters other than line breaks are printed in `<shown>` as they are (choice 1). If a later item fills point 6's "not UTF-8" path template, it can reuse this text.
- git, gh and shipcraft output that is not UTF-8 is a separate topic (the adapters read their output with their own rules); this item covers argv only.
- The notes repository's escapes table and planned-items table get this item's number and, after the merge, its sha. The orchestrating session does that, outside this repository.
- Live check: none needed. The change is a pure decode of argv inside the process, with no outside system. The CLI cases already run the real binary.

## Frozen interface

No stub, and no Rust signature is frozen: no item is added or changed in a library crate, and the tests call only `env!("CARGO_BIN_EXE_orq")` and read `clippy.toml` and `Cargo.toml`. A RED that adds a stub or a `pub` item stops and reports. The decoding in `orq-cli` is private, and its form is the GREEN's choice; the results below are not.

The binary, for every argv and every program name, with stderr writable:
- the exit code is 0, 1, 2 or 128 + n, never 101, and stderr never contains `panicked`;
- the usage lines are today's, unchanged, one line on stderr, nothing on stdout, exit 2:
  - `orq: usage: orq run <project> <item> [--dry-run] | orq --version` (`USAGE`, for `run`, an unknown command and `--version`);
  - `orq: usage: orq report <project> [<item>] [--json]`;
  - `orq: usage: orq status <file> [--json]`;
  - `orq: usage: orq queue <file> [--once]`;
  - `orq: usage: orq pending <file> [--json]`.
- the refusal for a value that is not UTF-8, exactly three lines on stderr, each ending in `\n`, nothing on stdout, exit 1:

```text
orq refused: argument <shown> is not UTF-8
Why: orq reads paths and item ids as UTF-8 text, and its journal, queue and slot files hold them as UTF-8
Next: give that argument in UTF-8 (rename the file or folder if its name is not), then run orq again
```

The refusal is `orq_core::Refusal::new("orq", &format!("argument {shown} is not UTF-8"), WHY, NEXT)` printed with `say` (item 063) or, while item 063 is not on the base, `eprintln!`, where `shown` is `OsStr::to_string_lossy` of the whole argument and `WHY` and `NEXT` are the texts after `Why: ` and `Next: ` above. `Refusal::new` folds line breaks: it splits the text at every `\n` and `\r`, trims whitespace from each piece, drops the empty pieces and joins the rest with one space. For one 0xFF byte, `to_string_lossy` gives U+FFFD, the bytes `EF BF BD`.

`clippy.toml` at the workspace root: a TOML table whose `disallowed-methods` key is an array holding a table with `path = "std::env::args"` and a non-empty `reason` string.

## Acceptance criteria (countable)

Criteria 1 to 12 are each one `#[test]` function, with the name given. Criterion 13 has no test: the RED writes no test that reads `docs/`; the orchestrating session runs its commands. "Fails at the base" marks a case that must fail before the GREEN (measured at a39c229 and at 7e3ea91: every non-UTF-8 argv, and a non-UTF-8 program name, exits 101, and `clippy.toml` does not exist).

Neither new test file calls `std::env::args`. The GREEN's `clippy.toml` bans it, and a locked file that called it would fail the lint job with no way for the GREEN to fix it. `std::env::args_os`, `env!` and `CommandExt::arg0` are fine.

### In `orq-cli` (`crates/orq-cli/tests/argv_utf8.rs`)

A new file. It imports `std::ffi::{OsStr, OsString}`, `std::os::unix::ffi::OsStrExt` and `std::os::unix::process::CommandExt`. Its helpers, adapted from `run_dry_run.rs`, keep only what this file uses (clippy runs with `-D warnings`):
- `Temp` as in `run_dry_run.rs`: a folder under `env!("CARGO_TARGET_TMPDIR")` with the prefix `item057-`, its `root` canonicalized, removed on drop.
- `os(bytes: &[u8]) -> OsString` is `OsStr::from_bytes(bytes).to_os_string()`.
- `tripwires(temp: &Temp)` writes `<root>/bin/shipcraft`, `<root>/bin/git`, `<root>/bin/gh`, `<root>/bin/codex` and `<root>/bin/claude`, mode 755, each `#!/bin/sh` that appends its own name and a newline to `<root>/ran`, then exits 3.
- `invoke_as(temp: &Temp, arg0: Option<&OsStr>, args: &[OsString]) -> Output` runs `env!("CARGO_BIN_EXE_orq")` with those arguments, `.arg0(arg0)` when it is `Some`, `.current_dir(&temp.root)`, `PATH` set to `<root>/bin:/usr/bin:/bin`, and `env_remove` of `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, `GIT_COMMON_DIR` and `ORQ_SESSION`. `invoke(temp, args)` is `invoke_as(temp, None, args)`.
- `not_utf8(shown: &str) -> String` is the expected stderr, exactly three lines, each ending in `\n`: `orq refused: argument <shown> is not UTF-8`, then the Why and the Next of the Frozen interface.
- The five usage lines of the Frozen interface as constants, each compared as the line plus `\n`.

Every case creates a `Temp`, calls `tripwires(&temp)` first, and, for every argv it runs, asserts: the exit code is the one given (never 101), stdout is empty, stderr does not contain `panicked`, and stderr equals the text given, byte for byte. `<root>/ran` does not exist at the end. In the argv lists below, `<FF>` is the byte 0xFF inside that argument, `<LF>` 0x0A and `<CR>` 0x0D, and `�` is U+FFFD in the expected text. No project, queue file or item file exists in `<root>` unless a case says so.

1. `non_utf8_command_word_is_usage`. `[<FF>]` and `[r<FF>n, proj, 002]`: exit 2, stderr `USAGE`. And `[bogus]` run with the program name `orq<FF>` (`invoke_as` with `Some(&os(b"orq\xFF"))`): exit 2, stderr `USAGE`. Fails at the base.
2. `non_utf8_after_unknown_command_or_version_is_usage` (boundary of 1). `[bogus, x<FF>]` and `[--version, <FF>]`: exit 2, stderr `USAGE`. Fails at the base.
3. `non_utf8_run_project_and_item_are_refused`. Exit 1 for each: `[run, proj<FF>, 002, --dry-run]` gives `not_utf8("proj�")`; `[run, proj<FF>, 002]` (no `--dry-run`) gives the same; `[run, proj, 0<FF>02, --dry-run]` gives `not_utf8("0�02")`. Fails at the base.
4. `non_utf8_item_with_queue_is_refused_before_the_id_check` (spec-06's reading). `[run, proj, 0<FF>2, --queue=<root>/q.toml]` (the queue file does not exist): exit 1, `not_utf8("0�2")`. Control in the same case: `[run, proj, x/y.md, --queue=<root>/q.toml]`: exit 2, `USAGE`. Fails at the base.
5. `non_utf8_path_flag_values_are_refused`. Exit 1 for each, none with `--dry-run`: `[run, proj, 002, --queue=q<FF>.toml]` gives `not_utf8("--queue=q�.toml")`; `[run, proj, 002, --notify=/n<FF>]` gives `not_utf8("--notify=/n�")`; `[run, proj, 002, --notify=n<FF>]` (relative) gives `not_utf8("--notify=n�")`. Fails at the base.
6. `non_utf8_flag_names_and_numeric_values_are_usage` (boundary of 5). Each of these appended to `[run, proj, 002]` gives exit 2 and `USAGE`: `--ci-cap=<FF>`, `--review-cap=<FF>`, `--merge-wait=<FF>`, `--dry<FF>`, `--not<FF>ify=/x`, `-<FF>`, `--bogus=/x<FF>` (an unknown flag whose name is UTF-8 and whose value is not) and `--queued=q<FF>` (a name that only starts with `--queue`). Fails at the base.
7. `non_utf8_flags_get_their_commands_usage` (boundary of 6). Exit 2 for each: `[status, --json<FF>, q.toml]` and `[status, --queue=q<FF>]` give `STATUS_USAGE`; `[report, --x<FF>, proj]` gives `REPORT_USAGE`; `[queue, --once<FF>, q.toml]` gives `QUEUE_USAGE`; `[pending, --js<FF>on, q.toml]` gives `PENDING_USAGE`. Fails at the base.
8. `non_utf8_status_pending_and_report_arguments_are_refused`. Exit 1 for each: `[status, q<FF>.toml]` and `[pending, q<FF>.toml]` give `not_utf8("q�.toml")`; `[report, proj<FF>]` and `[report, proj<FF>, --json]` give `not_utf8("proj�")`; `[report, proj, 0<FF>2]` gives `not_utf8("0�2")`. Fails at the base.
9. `non_utf8_queue_file_is_refused_and_starts_nothing`. `[queue, q<FF>.toml]` and `[queue, --once, q<FF>.toml]`: exit 1, `not_utf8("q�.toml")`. The sorted `Vec<OsString>` of the file names directly in `<root>` (from `read_dir`) is the same before and after the two runs. The listing is a guard: the exact stderr is what enforces the refusal, since without a readable queue file no `<file>.orq` can be created either way. Fails at the base.
10. `first_non_utf8_argument_decides_before_other_usage_errors` (choice 2). Exit 1: `[run, p<FF>]` (no item) gives `not_utf8("p�")`; `[status, a, b<FF>]` gives `not_utf8("b�")`; `[run, --bogus, p<FF>, 002]` gives `not_utf8("p�")`; `[run, p<FF>, 0<FF>2]` gives `not_utf8("p�")`. Exit 2: `[run, --dry<FF>, p<FF>, 002]` gives `USAGE`. Fails at the base.
11. `refusal_stays_three_lines_for_a_line_break_in_the_argument` (boundary of choice 1). `[run, a<LF>b<FF>, 002]`, `[run, a<CR>b<FF>, 002]` and `[run, a<CR><LF>b<FF>, 002]`: exit 1, each `not_utf8("a b�")`. Fails at the base.

### In `orq-arch` (`crates/orq-arch/tests/clippy_bans.rs`)

A new file. It finds the repository root as `blueprint.rs` does (`CARGO_MANIFEST_DIR` joined with `../..`, canonicalized). It first asserts that `<repo>/Cargo.toml` exists, with the message `repository root not found (stale test binary? cargo clean -p orq-arch)`. It parses the files with `toml::Table`.

12. `clippy_toml_bans_std_env_args`. `<repo>/clippy.toml` exists and parses as TOML. Its `disallowed-methods` value is an array. Exactly one element is a table whose `path` is the string `std::env::args`, and that table's `reason` is a non-empty string. No element's `path` is `std::env::args_os`. `<repo>/Cargo.toml`'s `workspace.lints.clippy` table, when present, has neither a `disallowed_methods` nor a `disallowed-methods` key. Fails at the base (no `clippy.toml`).

### Docs and lint (no test; the orchestrating session checks it before the merge)

13. On the PR's head, each of these holds:
    - `test -f clippy.toml` succeeds, and `cargo clippy --workspace --all-targets --locked -- -D warnings` passes.
    - The ban fires. On a `git archive` copy of the PR head in a `mktemp -d` folder, with `let _ = std::env::args();` put as the first line of `fn main` in `crates/orq-cli/src/main.rs`, `cargo clippy -p orq-cli --all-targets --locked -- -D warnings` fails, and its output contains `use of a disallowed method`.
    - `test -f docs/escapes/pr8-65711026657a-F1.md` succeeds (item 056's GREEN left its record out; dfec887 added it later), and the file equals, byte for byte (`diff`), its block under Behavior: the lines inside the four-backtick fence that follows the file's name, without the fences.
    - ``grep -c '^| \[pr8-65711026657a-F1\]' docs/escapes/README.md`` prints 1, and that line equals the row under Behavior.
    - `grep -rnE '/Users/|/home/|/private/|/var/folders/|/tmp/|~/' docs/escapes/pr8-65711026657a-F1.md` prints nothing.

    A mismatch in the docs bullets does not reopen the GREEN (it makes one commit). The orchestrating session fixes it on main after the merge as a docs-only commit (AGENTS.md's mechanical lane) and the PR notes it. A failing clippy run, a missing `clippy.toml` or a ban that does not fire is a product defect, not a docs fix: it is a CI failure of the PR and goes through Shipcraft's normal fix path, never a commit on main.

### Locked cases the change could affect

None changes, and none is expected to fail (facts 7 and 8):
- The usage cases of fact 8, in `run_dry_run.rs`, `short_flags.rs`, `report.rs`, `status.rs`, `queue.rs`, `pending.rs` and `run_queue.rs`: their argv is all UTF-8, so decoding gives the same `Vec<String>` and the same dispatch.
- Every other `orq-cli` binary case: all pass UTF-8 argv and a UTF-8 program name.
- No locked file calls `std::env::args` (fact 3), so the new ban breaks no locked target.
- `crates/orq-arch/tests/blueprint.rs`: no crate and no dependency is added. If it fails with "repository root" NotFound after a checkout move, its test binary is stale (`cargo clean -p orq-arch`), not this change. The same holds for `clippy_bans.rs` (criterion 12), which finds the root the same way.
- `crates/orq-adapter-item-files/tests/item_areas.rs` (item 023 criterion 10) loads every `docs/items/*.md`, this file among them: its header has one `Area:` line naming two valid areas and one `Fixes release:` line with a well-formed tag; every other `Area:`, `Fixes release:` and `Reported at:` text here sits after the first `## ` heading or inside backticks. Whether the tag exists is checked when `orq run` starts the RED (item 040).
- `crates/orq-adapter-item-files/tests/item_card.rs` `repository_items_keep_loading_with_cards` (item 052) loads every `docs/items/*.md`, this file included: it loads, and its card is complete (no gaps, 13 criteria), so item 052's queue card gate lets a fresh queue entry start.

Which case is which rule's boundary (red.md's "two cases per rule"): the rule "a command word is usage" has criterion 1 as its ordinary case and 2 as its boundary. The rule "a value is refused" has criteria 3 and 8 as its ordinary cases, 4, 5 and 9 as its boundaries, and 11 for the text. The rule "a flag is usage" has criterion 6 as its ordinary case and 5 and 7 as its boundaries. Criterion 10 is the order rule (choice 2). Criterion 12 is the ban.

## Expected size

12 new test cases (criteria 1 to 12, one function each), at most 12. No locked case changes. All twelve fail at the base; no new case is a pure control (criterion 4 holds one control argv).

Lines, predicted:
- product code: about 50 lines in `main.rs` or a new `orq-cli` file (the decoding and its call in `main`, criteria 1 to 11), 4 in `clippy.toml` (criterion 12); about 55, at 1.44x 80;
- tests: about 275 lines in `argv_utf8.rs` (criteria 1 to 11, helpers included) and about 50 in `clippy_bans.rs` (criterion 12);
- docs: about 115 lines in the record and 1 in `docs/escapes/README.md` (criterion 13).

About 495 lines in all, about 715 at 1.44x, under the 1,000-line split rule. If the RED cannot cover a criterion within 12 cases, it stops before `shipcraft red` and reports.
