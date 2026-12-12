# Item 077: the support layer crate `orq-platform` holds every OS-specific operation behind `cfg`, and the two `links.rs` copies become one (plan P3, part 1 of 2)

Lane: behavior
Area: platform, links, agent, journal, arch, ci
Branch: item/077-support-layer

A new behavior, not a fix of shipped behavior. ADR-011 puts every OS-specific operation behind one support layer, "with `cfg(unix)` and `cfg(windows)` in that layer only" (`docs/adr/adr-011.md:34`), in a crate of its own layer that "has no `orq-adapter-` name and depends on nothing in the workspace" (`docs/adr/adr-011.md:36`). Today that code lives in four adapters and the command line with no `cfg` at all (Measured, fact 1), and `crates/orq-adapter-agent/src/links.rs` and `crates/orq-adapter-journal/src/links.rs` are the same 107 lines twice (fact 2). This item creates the crate `orq-platform` in a new blueprint layer `support`, gives it the whole interface of ADR-011's list (process groups and their signals, the pid and group probes, the SIGHUP probe, the short temp folder, opening a file privately, without following a link or without waiting, private folders, the executable check, file identity, link count and owner, positional reads and writes), each with a Unix arm that is the code it replaces and a Windows arm that refuses with "not supported on Windows yet; use WSL" (ADR-011, stage 1). It moves `links.rs` there once, so the agent and the journal adapters call one copy. The guard that every crate root holds item 075's `#![forbid(...)]` block is item 084's (`docs/items/item-084-forbid-block-guard.md`), merged on main at 67b4c25; this item's new crate root holds the block from the RED, so that guard covers it (choice 8).

The change is split by size (choice 2). This part creates the crate and its interface and moves `links.rs`. Part 2, item 091 (`docs/items/item-091-support-layer-callers.md`), switches every other Unix-only site of the adapters and `orq-cli` to the crate, adds an `orq-arch` scan that refuses OS-specific code outside the support layer, and adds `cargo check --workspace` to the Windows job. On Unix nothing a user sees changes in either part: every locked test passes unchanged (fact 6, and the pre-RED gate of Process for this part alone).

Status: draft by Claude for the RED. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, with a RED and a GREEN. The crate's functions are a new public interface, and their cases fail against stubs (14 of the 15 cases fail at RED, Acceptance criteria). A mechanical move would leave the crate's interface with no locked case.
- choice 2: the split. A prototype of the whole of ADR-011's support layer (crate, every call site switched, both `orq-arch` judges, built on 4c0eec3 in a scratch copy) adds 710 product lines (fact 7), plus about 3 lines of CI and 15 of docs: about 728, 1,048 at 1.44x, over the 1,000-line split rule. So the whole change splits along its natural seam: this item (the crate, its tests, the one `links.rs`: about 509 product lines, about 733 at 1.44x, Expected size) and item 091 (the other call sites, the OS-specific scan and the Windows workspace check; its own file gives its size). The figures for this item are apportioned from the whole prototype by file (fact 7), not measured on this item alone; the pre-RED gate of Process builds this item alone and measures it. This item leaves the other sites as they are, so the adapters keep their `libc` dependency until item 091.
- choice 3: the crate is `orq-platform` (library `orq_platform`), the answer to ADR-011's open question "What is the support layer's crate named?" (`docs/adr/adr-011.md:69`). `platform` says what it holds (the OS), has no `orq-adapter-` prefix (`docs/adr/adr-011.md:36`), and avoids `-sys`, which Rust reserves by convention for raw FFI bindings. Open decision (a).
- choice 4: the blueprint (`architecture/blueprint.toml`) gains, between `[layers.entry]` and `[layers.tooling]`, the layer `support` with `crates = ["orq-platform"]`, `may_depend_on = []` and `external = ["libc"]`, and `adapters` and `entry` add `"support"` to their `may_depend_on` (exact text: Behavior). `may_depend_on = []` is ADR-011's "depends on nothing in the workspace", enforced by the locked `every_crate_follows_the_blueprint` (`crates/orq-arch/tests/blueprint.rs:101-110`) since item 074. `external = ["libc"]` keeps the layer to the one crate it needs. ADR-012's `app` layer will add `support` to its own list in item 080 (`docs/adr/adr-011.md:36`). The RED writes this change (choice 9).
- choice 5: the shape of the interface. The crate depends on nothing in the workspace, so it cannot return `ToolError` or `Refusal`. Every operation that can fail returns `std::io::Result`, and its Windows arm returns `Err(orq_platform::unsupported())`: kind `Unsupported`, text `UNSUPPORTED` = `not supported on Windows yet; use WSL`. Each caller wraps that error as it wraps an I/O error today, so on Windows a user reads, for example, `cannot start <program>: not supported on Windows yet; use WSL` (item 091), never a panic and never a half run (`docs/adr/adr-011.md:33`). Four probes answer a value, not an error, because their callers read a yes or no and a "no" is the safe answer: `is_executable` (`false`: the program is "not an executable regular file"), `exit_signal` (`None`), `no_such_process` (`false`: the folder is kept as alive) and `hangup_ignored` (`false`). The Windows arms are written `#[cfg(not(unix))]`, not `#[cfg(windows)]`, so the crate compiles on every target with no third arm; the amendment of choice 13 records both departures from ADR-011's wording. Open decision (b).
- choice 6: every Unix arm is the code it replaces, call for call: the same `/bin/kill` arguments and streams (`crates/orq-adapter-agent/src/lib.rs:994-1001`, 919-930), the same `/bin/sh -c 'kill -HUP $$'` (`crates/orq-cli/src/main.rs:1584-1592`), `fs::canonicalize("/tmp")` (`crates/orq-adapter-agent/src/lib.rs:842`), `DirBuilder::mode(0o700)`, `OpenOptionsExt::mode(0o600)`, `custom_flags(libc::O_NOFOLLOW)` and `custom_flags(libc::O_NONBLOCK)`, `Permissions::from_mode(0o700)`, `mode() & 0o111 != 0`, `dev()`/`ino()`, `nlink()`, `uid()`, `FileExt::read_exact_at`/`write_all_at`, `CommandExt::process_group(0)` and `arg0`, `ExitStatusExt::signal`. `signal_group` returns the `ExitStatus` of `/bin/kill`, not a `bool`, because its callers read it three ways: success (`crates/orq-adapter-notify/src/lib.rs:81`, `crates/orq-adapter-agent/src/lib.rs:673`), failure (`crates/orq-adapter-agent/src/lib.rs:1011`) and "no exit code" against exit 0 against another code, printed (`crates/orq-adapter-journal/src/slots.rs:120-124`).
- choice 7: `links.rs` moves to `crates/orq-platform/src/links.rs` as `pub mod links`, with four changes only: `pub(crate)` becomes `pub`; the header's paragraph on the two copies (8-10) becomes one line saying where it came from; `open` gains a fourth argument `flags: OpenFlags` and opens through `orq_platform::open` with `no_follow` forced on, so `crates/orq-adapter-journal/src/answers.rs:157-160` (mode `0o600`, then `links::open`) can drop its `std::os` mode call in item 091; and `folders` gains a `#[cfg(not(unix))]` arm that returns `Err(Refused::Io(crate::unsupported()))` before it creates anything, so on Windows it never leaves empty folders behind a later refusal (ADR-011: "never half-runs", `docs/adr/adr-011.md:33`). Every caller in this item passes `OpenFlags::default()`, which adds nothing to what the options already hold. `real_root` only reads, uses only portable `std` and keeps no `cfg`; `is_loop` reads `ELOOP` under `cfg(unix)` and is `false` on Windows, where `open` refuses before it opens.
- choice 8: item 075's open decision (a), a guard that every crate root holds item 075's block, is item 084's, not this item's (open decision (d), taken). Item 084 merged at 67b4c25: its judge `orq_arch::panic_block_violations` (`crates/orq-arch/src/lib.rs:283`) reads each root's leading inner attributes (`//` lines and whitespace skipped, the first item ends them) and accepts the `forbid` form and the `deny` form item 075 documents, so it also refuses a block in a comment or inside a `mod`, which a raw-text match would pass. Its locked real-workspace case `every_crate_root_holds_the_panic_block` (`crates/orq-arch/tests/crate_roots.rs:162-205`) takes every crate of every blueprint layer, finds their lib and bin roots through `cargo metadata --no-deps`, fails when a blueprint crate has no root ("blueprint crate `{name}` has no crate root") and asks for at least 10 roots. This item adds nothing to `orq-arch`. Its stub crate is a workspace member from the RED (`Cargo.toml:3`, `members = ["crates/*"]`) with a lib target, and its `src/lib.rs` holds item 075's block, exactly, after the module comment and before the first item (choice 9), so that case covers `orq-platform` through the blueprint from the RED on (11 roots).
- choice 9: the RED. The locked `every_crate_follows_the_blueprint` fails on a crate in no layer, the locked `no_product_crate_has_tests_in_src` (`crates/orq-arch/tests/sources.rs:189-...`) panics on a listed crate whose `src/` is missing, and item 084's locked `every_crate_root_holds_the_panic_block` fails on a listed crate with no root or a root without the block (choice 8). So the RED commit holds the stub crate (`Cargo.toml`, `src/lib.rs` with item 075's block and the stubs, `src/links.rs` with stubs), the blueprint change of choice 4 and the `Cargo.lock` entry, beside the tests and the lock. The stubs: every function that returns `io::Result` or `Result` returns `Err(unsupported())` (`links::folders` and `links::open` return `Err(Refused::Io(crate::unsupported()))`, `links::real_root` returns `Err(String::new())`); the `bool` ones return `false`; `exit_signal` returns `None`. `UNSUPPORTED` and `unsupported()` are written whole at RED: they are the shared refusal, and their case is a control. A stub's unused argument takes a leading `_` (AGENTS.md). The crate's manifest already holds `[target.'cfg(unix)'.dependencies] libc = "0.2"` at RED. No adapter and no `orq-arch` source changes at RED.
- choice 10: the GREEN fills the crate (Behavior), deletes both `links.rs` copies and their `mod links;` (`crates/orq-adapter-agent/src/lib.rs:1233`, `crates/orq-adapter-journal/src/lib.rs:838`), adds `orq-platform = { path = "../orq-platform" }` to `crates/orq-adapter-agent/Cargo.toml` and `crates/orq-adapter-journal/Cargo.toml`, imports `orq_platform::links` (and `OpenFlags`) in both `lib.rs`, replaces `crate::links::` with `orq_platform::links::` (`crates/orq-adapter-agent/src/children.rs:53`, 80; `crates/orq-adapter-journal/src/slots.rs:59`, 251; `item_locks.rs:171`, 179, 197; `answers.rs:140`, 160-163; `queue_lock.rs:102`, 126), and passes `OpenFlags::default()` as the new last argument of the six `links::open` calls (`crates/orq-adapter-agent/src/lib.rs:571`, 623; `crates/orq-adapter-journal/src/lib.rs:587`, 687, 941; `answers.rs:160`). The two new path dependencies add `"orq-platform"` to both adapters' entries in `Cargo.lock`: the GREEN updates it with one build without `--locked`, then runs `cargo fmt`, clippy and the tests with `--locked`. `libc` stays in both adapters' manifests: their other `O_NOFOLLOW` sites move in item 091. The GREEN writes the docs and the CI step of choice 12.
- choice 11: the crate's tests live in `crates/orq-platform/tests/` (item 074: never in `src/`). They run on Unix only, as the whole suite does (macOS and Linux, `.github/workflows/ci.yml:31-45`); each test file starts with `#![cfg(unix)]` so a later Windows test job compiles them to nothing. The Windows arms are checked by compilation only (choice 12, L1).
- choice 12: CI, found by text, not by line number, because item 083 edits the same job first. In `.github/workflows/ci.yml`'s `windows-core` job, after the last step that runs on `orq-core` (`Check orq-core`, and `Test orq-core` once item 083 has added it), the GREEN adds a step `- name: Check orq-platform` / `run: cargo check -p orq-platform --locked`, with no `continue-on-error`. In the job's header comment, the line that names item 077 (`# Planned item 077 adds `cargo check --workspace` here.`, `.github/workflows/ci.yml:68` at 5eecda4; item 083 keeps the header byte for byte, its choice 8) becomes `# Item 091 adds `cargo check --workspace` here; item 077 checks orq-platform.`; if no header line names item 077, the GREEN stops and reports. Item 083's locked `windows_core_job_runs_the_core_tests` reads this job: the edit keeps its `run: cargo test -p orq-core --locked` line. The prototype's Windows check of the crate (fact 8) is clean. Item 091 replaces the step with the whole workspace.
- choice 13: the decision record. ADR-011 names item 077 for the whole support layer and for `cargo check --workspace` on Windows (`docs/adr/adr-011.md:32`, 34), and leaves the crate's name open (`docs/adr/adr-011.md:69`). The blueprint asks the PR that changes it to name its ADR (`architecture/blueprint.toml:2`). So the orchestrating session commits `docs/adr/adr-011-amendment-support-layer.md` on main as docs, with this file and item 091's, before the RED, as 528d8aa did for item 074; the RED stops if it is missing (Process). It says, in substance: the crate is `orq-platform` in the layer `support` (`external = ["libc"]`); planned item 077 is done in two items, 077 and 091, and `cargo check --workspace` on Windows comes with 091; the Windows arms are `cfg(not(unix))`, which covers `cfg(windows)` and every other target; `O_NONBLOCK` (`crates/orq-adapter-journal/src/answers.rs:111`), `arg0`, the hard-link count and `ExitStatusExt::signal` join the inventory of Context (fact 1), which missed them; raw argv bytes need no support function, because `OsStr::as_encoded_bytes` is portable and gives the same bytes as `OsStrExt::as_bytes` on Unix (item 091; open decision (g)); the four probes of choice 5 answer their safe value on Windows; between items 077 and 091, `/bin/kill` is written in `orq-platform` and still in the three adapters, until item 091 switches them (ADR-011 asks for one implementation); and the short temp folder stays `/tmp` on Unix (`short_temp_dir`), which supersedes the sentence of `docs/adr/adr-002-amendment-agent-profiles.md:55` that its place changes with item 077. ADR-011's own text changes only in its "Implementation at main" line, in the GREEN (Behavior, "Docs and CI").
- choice 14: not a fix of shipped behavior: no `Fixes release:` line, and `shipcraft red` runs without `--fix`.
- choice 15: Area `platform, links, agent, journal, arch, ci`. `platform` is the new crate (a new name), `links` item 068's symlink refusal (a new name; item 068 used `journal` and `agent`), `agent` and `journal` the two adapters whose `links.rs` goes (ten earlier items each), `arch` the blueprint, which the locked `orq-arch` cases read and item 080 also edits (item 074's area), `ci` the Windows job (a new name; item 076 changed the same job).
- choice 16: the order: 086, 083, then this item, then 091. Item 084 merged at 67b4c25 and item 085 at 5eecda4. Item 086 (fixture git maintenance, `Area: *`) runs next and item 083 after it; this item runs after both. Item 083 (the core's path text on Windows) adds `cargo test -p orq-core --locked` to the same `windows-core` job and its locked `windows_core_job_runs_the_core_tests` (a new `crates/orq-arch/tests/windows_ci.rs`), and declares `Area: *` (`docs/items/item-083-core-portable-paths.md`), so the queue never runs it beside another item; the two share only the job's steps, and choice 12 finds its places by text. Item 084's block guard, which this item's new crate must meet, is on main (choice 8). Item 091 runs after this item merges (it calls this item's interface). The architecture plan's order table lists item 077 as waiting for 083 and 084; item 091, which the table does not name, comes after it by this split.
- choice 17: the second half is item 091, not `077b`. The locked `repository_items_keep_loading_with_cards` (`crates/orq-adapter-item-files/tests/item_card.rs:202-239`) parses every item id in `docs/items/` as a number (line 224): a file `item-077b-....md` makes it panic (checked in the scratch copy: it fails at `item_card.rs:224:37`). The plan's order table holds 083 to 088, and its "089+" row names two entries (Q2, concept comments, and Q3, a test kit crate), read here as 089 and 090; so 091 is the first number that reading leaves free. Open decision (e).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) the crate's name, `orq-platform` (choice 3). `orq-os` or `orq-support` are the alternatives; a rename later touches the blueprint, three manifests and every `use`.
- (b) the four probes' Windows answers (choice 5): a safe value rather than the WSL refusal. A stage-2 port replaces every Windows arm, and some signatures too (L6).
- (c) no longer open: the guard and how it finds the roots are item 084's (choice 8).
- (d) taken: item 084 keeps the block guard, and this item carries none (choice 8). The other branch, this item keeping a guard and item 084 dropped, would need 084's locked cases undone, so it closed when item 084 merged (67b4c25).
- (e) the second half's number, 091 (choice 17).
- (f) a name rule (`orq-adapter-*` only in `adapters`, and no `orq-adapter-` name elsewhere), left open by item 074 (open decision (a) there) for this item. Not added: the blueprint keeps the name in a comment, and the support crate's name follows ADR-011 without a check. The PR lists it as a follow-up for a later `orq-arch` item, so ADR-011's rule (`docs/adr/adr-011.md:36`) is not lost.
- (g) raw argv bytes (choice 13): ADR-011 lists them among what the support layer owns (`docs/adr/adr-011.md:34`); item 091 reads them with the portable `OsStr::as_encoded_bytes` and adds no support function. The alternative is a thin `orq_platform::arg_bytes` wrapper, which would hold no `cfg`.

The file is `docs/items/item-077-support-layer.md`, so the branch is `item/077-support-layer`. Run it with plain `orq run`, or a queue entry without `--draft`, from main after items 086 and 083 merge (choice 16; item 084 is on main since 67b4c25), once this file, item 091's file and the ADR-011 amendment (choice 13) are committed there and the pre-RED gate of Process has passed.

Sources:
- AGENTS.md (the Shipcraft block: lanes, at most about 40 cases, locked tests, RED and GREEN; format and lint), `.shipcraft/briefs/red.md` and `green.md`, `.shipcraft.toml:7` (`test_globs`).
- ADR-011 (`docs/adr/adr-011.md`: the inventory 11-24, the decision 28-39, what a native port needs 41-50, open questions 67-71), ADR-004 and its amendment (`docs/adr/adr-004-amendment-arch-guardrails.md`), the ADR-002 amendment (`docs/adr/adr-002-amendment-agent-profiles.md:55`), the architecture plan, P3.
- Items 068 (the symlink refusal and its `links.rs`), 074 (`docs/items/item-074-arch-guardrails.md`, choice 4: "item 077 needs no change to `orq-arch`" for the layer rule; L6), 075 (`docs/items/item-075-panic-lints.md`, the block, choice 6, open decision (a)), 076 (the `windows-core` job), 083 (`docs/items/item-083-core-portable-paths.md`, choice 8 and criterion 5), 084 (`docs/items/item-084-forbid-block-guard.md`, choices 3 and 12, criterion 3).
- Code read at cc7d87c (main after #128) and re-checked at 5eecda4 (main after items 084 and 085; under `crates/`, only `crates/orq-arch/src/lib.rs`, the new `crates/orq-arch/tests/crate_roots.rs` and `orq-cli` test files changed in between, and `architecture/blueprint.toml` and `.github/workflows/ci.yml` did not): every file named in fact 1; `crates/orq-arch/tests/crate_roots.rs`; `architecture/blueprint.toml:9-28`; `crates/orq-arch/src/lib.rs`, `crates/orq-arch/tests/blueprint.rs`, `crates/orq-arch/tests/sources.rs`; `.github/workflows/ci.yml:65-85`; `crates/orq-adapter-item-files/tests/item_card.rs:202-239`; `docs/architecture.md`, `README.md:11`, `docs/specs/spec-06-environment-contract.md:30`.

## Discovery card

- Problem:
  - OS-specific code is spread over four adapters and the command line, with no `cfg` (fact 1), so the workspace does not compile on Windows (`docs/adr/adr-011.md:13`), and each new item can add more of it anywhere.
  - Item 068's symlink refusal is two copies of the same 107 lines (fact 2), kept the same only by a comment, because an adapter may not depend on another adapter.
- Success signal:
  - `orq-platform` exists in the layer `support`, depends on no workspace crate and on `libc` only, and `cargo check -p orq-platform` passes for a Windows target (fact 8);
  - each operation of ADR-011's list has one function there, whose Unix behavior the crate's own cases pin (criteria 1 to 15; `hangup_ignored` through item 091, L2), and the agent and the journal adapters use its one `links` module;
  - every locked test passes unchanged (fact 6 and the pre-RED gate), item 084's root guard among them.
- Out of this item:
  - switching the other Unix-only sites, the OS-specific scan, `cargo check --workspace` on Windows, the signal watch's `cfg(unix)` in `orq-cli` (item 091);
  - the crate root guard (item 084);
  - any native Windows behavior (ADR-011 stage 2);
  - deadlines for external commands (item 078).
- Process:
  - Before the RED, the orchestrating session commits this file, item 091's file and the ADR-011 amendment (choice 13) on main as docs, with the amendment's row in `docs/README.md`'s Decisions table, right after the `adr/adr-011.md` row: `| `adr/adr-011-amendment-support-layer.md` | Amendment: the support layer crate `orq-platform`, its two items (077 and 091) and its Windows answers |`. It commits them after `cargo test -p orq-adapter-item-files --locked` passes with both files in `docs/items/` (it passed at 5eecda4 with both files and the amendment in place).
  - The pre-RED gate (the prototype measured this item and item 091 together, fact 6; this item alone was not built). After items 086 and 083 merge (item 084 is on main), the orchestrating session builds this item alone on main in a scratch copy with its own target folder: the RED state (choice 9) and the GREEN state (choices 7, 10 and 12 and Behavior, the other sites of fact 1 untouched, `libc` left in both adapters). It checks: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` clean on both; at RED, criteria 1 to 8 and 10 to 15 fail, criterion 9 passes, and every locked case passes; at GREEN, `env -u ORQ_SESSION cargo test --workspace --locked` passes and `cargo check -p orq-platform --locked --target x86_64-pc-windows-msvc` is clean. It records the GREEN state's `git diff --no-renames --numstat` without tests in the PR body. If a check fails, or the product lines times 1.44 exceed 1,000, it stops and amends this file before the RED. The scratch copy is deleted.
  - The RED starts from main after items 086 and 083. It stops and reports if `docs/adr/adr-011-amendment-support-layer.md` is missing, if `orq_arch::panic_block_violations` or `crates/orq-arch/tests/crate_roots.rs` (item 084) is missing (both are on main since 67b4c25, so this check passes unless they were removed), or if the blueprint's layers or either `links.rs` changed after 5eecda4 (neither changed between cc7d87c and 5eecda4). It re-reads `.github/workflows/ci.yml` for choice 12.
  - The RED writes the stub crate, the blueprint change and the lockfile entry (choice 9), and the three new test files of Acceptance criteria. It changes no existing test and no `orq-arch` source.
  - At RED, criteria 1 to 8 and 10 to 15 fail (14 cases); criterion 9 (`unsupported`) is the control and passes. Every locked case passes, `every_crate_follows_the_blueprint`, `no_product_crate_has_tests_in_src` and item 084's `every_crate_root_holds_the_panic_block` among them. If the control fails, another criterion passes, or a locked case fails, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`), and commits the tests, the stub crate, the blueprint, `Cargo.lock` and the lock in one commit, `test: RED for item 077`.
  - The GREEN does choice 10 and choice 12 and the docs of Behavior, updates `Cargo.lock` with one build without `--locked`, runs `cargo fmt`, clippy and the affected tests with `--locked` (`orq-platform`, `orq-arch`, `orq-adapter-agent`, `orq-adapter-journal`, and the `orq-cli` test files whose names hold `symlink`, `queue`, `answer`, `json` or `run_item_lock`), and makes one commit. The PR names ADR-011 and its amendment for the blueprint change.
  - The PR's `windows-core` job is the only check that `orq-platform`'s Windows arms compile (choice 12, L1), since no case run on macOS sees them. The merge waits for that job to pass on the PR. `.shipcraft.toml` has `[execution] ci = "local"` and no `suite_checks`, and nothing here establishes that `shipcraft merge` reads that GitHub check, so the orchestrating session reads it itself (`gh pr checks <pr>` shows `windows-core` as pass) before `shipcraft merge`, including under the "merge when all green" rule, as item 083's Process does.
  - Hands-off is the source of truth for ADRs (ADR-010; `docs/README.md`). When the orchestrating session commits the ADR-011 amendment on main before the RED, it records the amendment's decision in Hands-off; after this item merges, it records there the "Implementation at main" changes of ADR-011 and of the amendment (Behavior, "Docs and CI"). Item 091 does the same for its own changes.

## Measured for this item

At 4c0eec3 (main after item 075), in a scratch copy with its own target folder, deleted afterwards, with the pinned toolchain (1.99.1) and, for the Windows checks, the same release's `x86_64-pc-windows-msvc` standard library (`cargo check --target`, no link). Between 4c0eec3 and cc7d87c, the only file under `crates/` that changed is `crates/orq-cli/src/main.rs` (11 lines added, 3 removed: a module comment, #127 and #128), so the lines of the other crates below hold at both; `main.rs`'s lines, and every other line this file cites, are given at cc7d87c. Between cc7d87c and 5eecda4 (items 084 and 085), the only product source that changed is `crates/orq-arch/src/lib.rs` (item 084's judge, appended after line 277, and one line of its module comment), so every line of fact 1, of the blueprint and of `.github/workflows/ci.yml` also holds at 5eecda4 (re-checked there). Facts 5 to 9 are the prototype's, of this item and item 091 together, at 4c0eec3.

1. The Unix-only sites, from `cargo check --workspace --keep-going --target x86_64-pc-windows-msvc` (4 crates fail: `orq-adapter-agent` 23 errors, `orq-adapter-journal` 28, `orq-adapter-item-files` 7, `orq-adapter-notify` 4; `orq-cli` is never reached) and from `grep` for `/bin/`, `"/tmp`, `std::os::unix`, `libc::`, `0o`, `process_group` and `kill` in `crates/*/src`:
   - `orq-adapter-agent`: `src/lib.rs:19` (`CommandExt`, `ExitStatusExt`), 273 and 295 (executable bits), 445 (`arg0`), 455 (`process_group(0)`), 672-675 (group probe, "cannot run /bin/kill"), 839-860 (`ClaudeTmp`: `/tmp` 842, `mode(0o700)` 850, `from_mode(0o700)` 854), 874-899 (`sweep_stale`, `uid()` 876 and 891), 919-930 (`no_such_process`, `/bin/kill -s 0 <pid>`, `LC_ALL=C`), 994-1001 (`group_kill`, `/bin/kill -s <signal> -- -<pgid>`), 1068 (`signal()`); `src/children.rs:7-8`, 55 (`mode(0o700)`), 76-77 (`mode(0o600)`, `O_NOFOLLOW`), 112 (`process_group(0)`), 146 (`signal()`); `src/links.rs:14`, 76, 79, 106.
   - `orq-adapter-journal`: `src/lib.rs:24` (`FileExt`), 180 (`read_exact_at`); `src/slots.rs:8`, 56 (`O_NOFOLLOW`), 113-124 (`/bin/kill -s 0 -- -<pid>`, status read three ways), 244 (`mode(0o700)`), 269 (`write_all_at`); `src/queue_lock.rs:9`, 95, 122-123, 159; `src/item_locks.rs:11`, 172, 194, 238; `src/answers.rs:12`, 94, 111 (`O_NONBLOCK`), 133, 158 (`mode(0o600)`), 188, 192; `src/links.rs:14`, 76, 79, 106.
   - `orq-adapter-item-files`: `src/lib.rs:681` and 698 (`dev()`, `ino()`); `src/queue_file.rs:12` and 105 (`nlink()`).
   - `orq-adapter-notify`: `src/lib.rs:74-81` (`/bin/kill -s KILL -- -<pgid>`), 87 and 94 (executable bits), 147-150 (`process_group(0)`).
   - `orq-cli` (at cc7d87c): `src/main.rs:752-753` (`mode(0o700)`), 1584-1592 (`hangup_ignored`, `/bin/sh -c 'kill -HUP $$'`), and the signal watch 55-56, 104, 195-202, 214-286, 1598-1622 (`signal_hook::iterator` and `SIGHUP`, which do not exist on Windows); `src/argv.rs:6` (`OsStrExt`) and its `as_bytes` calls 25-31.
   - `orq-adapter-git`, `-github`, `-shipcraft`, `orq-core`: none (`/dev/null` and `kill -INT` appear only in comments and messages).
   ADR-011's inventory misses four of these: `O_NONBLOCK`, `arg0`, `nlink()` and `signal()` (choice 13).
2. `crates/orq-adapter-agent/src/links.rs` and `crates/orq-adapter-journal/src/links.rs`: 107 lines each, the same bytes (`cmp`). Callers: fact 1 and choice 10 (6 `open`; 6 `folders`, 5 in the journal, `lib.rs:586`, 686, 791, 928, 1021, and 1 in the agent, `lib.rs:570`; 6 `real_root`; 4 `is_loop`, `children.rs:80`, `slots.rs:59`, `item_locks.rs:197`, `queue_lock.rs:126`).
3. The blueprint at cc7d87c (`architecture/blueprint.toml`, unchanged since 4c0eec3): `core` 9-13, `adapters` 15-18 (`may_depend_on = ["core"]`), `entry` 20-23 (`["core", "adapters"]`), `tooling` 25-28. `libc` is a dependency of `orq-adapter-agent` (`Cargo.toml:10`) and `orq-adapter-journal` (`Cargo.toml:10`); `signal-hook` of `orq-cli` (`Cargo.toml:22`).
4. The product crate roots at cc7d87c: the `src/lib.rs` of the seven adapters, `orq-core` and `orq-arch`, and `crates/orq-cli/src/main.rs` (its block at 18-26, after item 063's `#![forbid(...)]` at 12-17); each holds item 075's block (the prototype's raw-text check over them at 4c0eec3 found none missing). Item 084's guard checks them since its merge (67b4c25), and `orq-platform`'s from this item's RED (choice 8).
5. The prototype of the whole of P3, this item and item 091 together: the crate with the Frozen interface, every site of fact 1 switched, the signal watch behind `cfg(unix)` in `orq-cli`, and both `orq-arch` judges of that draft. `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings` are clean.
6. With fact 5's change and no test changed, `env -u ORQ_SESSION cargo test --workspace --locked` passes: 1,169 tests, 0 failed (main's own tests plus a throwaway probe, which was then removed). The locked cases that pin the moved code include item 068's `crates/orq-adapter-journal/tests/symlinked_writes.rs`, `crates/orq-adapter-agent/tests/symlinked_session_file.rs` and `crates/orq-cli/tests/run_symlinked_writes.rs`; the group kills and probes of `crates/orq-adapter-agent/tests/process.rs`, `stop_session.rs`, `session_group_wait.rs` and `children.rs`; the stale folder sweep of `crates/orq-adapter-agent/tests/stale_claude_tmp.rs`; the slot probes of `crates/orq-adapter-journal/tests/slot_probe.rs`; the modes of `crates/orq-adapter-journal/tests/answer_files.rs`, `queue_lock.rs`, `item_lock_files.rs` and `slot_files.rs`; the FIFO of `crates/orq-adapter-item-files/tests/queue_file_fifo.rs`; the identity of `wrong_test_identity.rs`; the SIGHUP probe of `crates/orq-cli/tests/queue_signals.rs` (`nohup`); and the argv bytes of `crates/orq-cli/tests/argv_utf8.rs`. This item alone was not run; the pre-RED gate runs it (Process).
7. Sizes in the prototype after `cargo fmt` (`git diff --no-renames --numstat`, tests left out): 710 added, 412 removed. The files this item keeps: `crates/orq-platform/src/lib.rs` 317, `crates/orq-platform/src/links.rs` 118, `crates/orq-platform/Cargo.toml` 12, `Cargo.lock` 12, `architecture/blueprint.toml` 9 (2 changed), the two adapter manifests 2, and about 20 in the `links` callers. The prototype's block guard in `orq-arch` (about 20 lines) left this item for item 084 (choice 8). Tests: `crates/orq-platform/tests/files.rs` 176, `process.rs` 88, `links.rs` 74.
8. Windows: with fact 5's change, `cargo check --workspace --locked --target x86_64-pc-windows-msvc` passes with no error and no warning. `orq-platform` alone checks clean, and so do the four adapters once their sites call it; `orq-cli` needs item 091's `cfg(unix)` on the signal watch (2 errors without it: `signal_hook::consts::SIGHUP` and `signal_hook::iterator`). The `cfg(not(unix))` arm of `links::folders` (choice 7) was added after the prototype; the pre-RED gate's Windows check covers it.
9. The RED state, checked in the prototype by replacing the crate's bodies with the stubs of choice 9: criteria 1 to 8 and 10 to 15 fail (14 cases), criterion 9 passes, and every locked `orq-arch` case passes (21 `#[test]` functions at cc7d87c, unchanged since 4c0eec3: `blueprint.rs` 10, `sources.rs` 10, `clippy_bans.rs` 1). At 5eecda4 there are 24: item 084 added `crate_roots.rs` 3. Item 083 adds `windows_ci.rs` 1 before this item, so the RED meets 25; the prototype did not run item 084's or item 083's cases, and the pre-RED gate does.

## Behavior

### `orq-platform` (`crates/orq-platform`, new; layer `support`)

`Cargo.toml`: package `orq-platform`, version `0.0.0`, the workspace's edition, rust-version and publish, `[target.'cfg(unix)'.dependencies] libc = "0.2"`, `[lints] workspace = true`. `src/lib.rs` starts with a module comment (the support layer of ADR-011; every OS-specific operation behind `cfg` in this crate only; on Unix each function does what the code it replaced did; elsewhere each refuses with `UNSUPPORTED` or answers the safe value its comment names), then item 075's block, exactly as in `crates/orq-core/src/lib.rs`. `cfg` appears in this crate only, as `#[cfg(unix)]` and `#[cfg(not(unix))]` blocks inside each function (choice 5).

| Function | Unix (the code it replaces) | Windows |
|---|---|---|
| `open(options, path, flags)` | `private`: `mode(0o600)`; `no_follow`: `O_NOFOLLOW`; `non_blocking`: `O_NONBLOCK` (both through one `custom_flags`, only when one is set); then `options.open(path)` | `Err(unsupported())` |
| `create_private_dir(path)` | `DirBuilder::new().mode(0o700).create(path)` (not recursive) | `Err(unsupported())` |
| `make_private_dir(path)` | `fs::set_permissions(path, Permissions::from_mode(0o700))` | `Err(unsupported())` |
| `is_executable(meta)` | `meta.permissions().mode() & 0o111 != 0` | `false` |
| `same_file(a, b)` | `Ok(a.dev() == b.dev() && a.ino() == b.ino())` | `Err(unsupported())` |
| `link_count(meta)` | `Ok(meta.nlink())` | `Err(unsupported())` |
| `owner(meta)` | `Ok(meta.uid())` | `Err(unsupported())` |
| `read_exact_at(file, buf, offset)` / `write_all_at(file, buf, offset)` | `FileExt::read_exact_at` / `write_all_at` | `Err(unsupported())` |
| `short_temp_dir()` | `fs::canonicalize("/tmp")` | `Err(unsupported())` |
| `own_group(command)` | `command.process_group(0)`, `Ok(())` | `Err(unsupported())` |
| `set_arg0(command, name)` | `command.arg0(name)`, `Ok(())` | `Err(unsupported())` |
| `exit_signal(status)` | `status.signal()` | `None` |
| `signal_group(signal, pgid)` | `/bin/kill -s <0, TERM or KILL> -- -<pgid>`, standard streams null, `.status()` | `Err(unsupported())` |
| `no_such_process(pid)` | `/bin/kill -s 0 <pid>` with `LC_ALL=C`, stdin and stdout null, stderr piped: `true` only when it failed and stderr holds `No such process` | `false` |
| `hangup_ignored()` | `/bin/sh -c 'kill -HUP $$'`, streams null: `true` when it exited 0 | `false` |
| `unsupported()` | `io::Error::new(ErrorKind::Unsupported, UNSUPPORTED)` (the same on every OS) | the same |

`links` (`src/links.rs`): the file of fact 2 with choice 7's changes; `folders` creates each part as today on Unix and, on Windows, returns `Err(Refused::Io(unsupported()))` before it creates anything; `open` refuses a symlink at the leaf before the open and maps an error that `is_loop` reads to `Refused::Link(leaf)`, as today; `is_loop` is `e.raw_os_error() == Some(libc::ELOOP)` on Unix and `false` on Windows.

### The adapters (GREEN, choice 10)

Both `links.rs` go; the agent and the journal call `orq_platform::links`, with `OpenFlags::default()` as `open`'s new argument. No other line of an adapter changes in this item, and no message changes.

### Docs and CI (in the GREEN commit)

Each doc place is found by its text, not its line number: item 084 (merged at 67b4c25) and item 083 (before this item) edit the same files.

- `architecture/blueprint.toml`: choice 4, exactly (the RED writes it):

  ```toml
  [layers.adapters]
  ...
  may_depend_on = ["core", "support"]

  [layers.entry]
  ...
  may_depend_on = ["core", "adapters", "support"]

  [layers.support]
  # OS-specific code behind cfg, in this layer only (ADR-011; items 077 and 091).
  # Not an adapter: it implements no port; the adapters and the entry use it.
  crates = ["orq-platform"]
  may_depend_on = []
  external = ["libc"]
  ```
- `docs/architecture.md`, `## Layers`: the layer table gains a row between `entry` and `tooling`: `| support | `orq-platform` | nothing | Every OS-specific operation, behind `cfg` (ADR-011, items 077 and 091) |`; the adapters' and the entry's "May depend on" cells add `support`. `### Planned layers`: the `support` row goes, and "Two layers are decided but not built. Neither is in `architecture/blueprint.toml` or `crates/` yet." becomes "One layer is decided but not built. It is not in `architecture/blueprint.toml` or `crates/` yet."; the sentence "Until item 080, `entry` may depend on `core` and `adapters`," becomes "Until item 080, `entry` may depend on `core`, `adapters` and `support`,". The rule on item 075's block is item 084's and does not change here.
- `docs/adr/adr-011.md`, the "Implementation at main" line: the sentence "The support layer (item 077) and the deadline on external commands (item 078) are planned." becomes "Item 077 added the support layer crate `orq-platform`; item 091, which moves the rest of the OS-specific code into it, and the deadline on external commands (item 078) are planned." Item 083 changes the line's first sentence; this edit leaves it as it finds it.
- `README.md`, the Windows bullet: "The support layer that lets the whole workspace compile there, and stage 2 (a native port), are planned." becomes "The support layer exists (`orq-platform`, item 077); moving the rest of the OS-specific code into it, so the whole workspace compiles there (item 091), and stage 2 (a native port) are planned."
- `docs/specs/spec-06-environment-contract.md`, the sentence item 083 writes, "A `windows-latest` job (`windows-core`) runs `cargo check -p orq-core` and `cargo test -p orq-core` only (items 076 and 083).", becomes "A `windows-latest` job (`windows-core`) runs `cargo check -p orq-core`, `cargo test -p orq-core` and `cargo check -p orq-platform` only (items 076, 083 and 077)."; the rest of that bullet stays. If item 083's sentence is not there, the GREEN stops and reports.
- `docs/specs/spec-06-environment-contract.md`, the bullet "The rest of the workspace does not compile on Windows": "The support layer that fixes this is planned (item 077)" becomes "The support layer that fixes this exists (item 077), and moving these uses into it is planned (item 091)". The rest stays true until item 091.
- `docs/adr/adr-011-amendment-support-layer.md`, its "Implementation at main" line: "not implemented; items 077 and 091 are planned." becomes "partly implemented: item 077 added the crate `orq-platform` in the layer `support` and its one `links` module; item 091, which moves the rest of the OS-specific code into it and checks the workspace on Windows, is planned."
- `.github/workflows/ci.yml`: choice 12.

## Frozen interface

New crate `orq-platform`, library `orq_platform`, in `crates/orq-platform/src/lib.rs`:

```rust
/// The text of every refusal on Windows before ADR-011's stage 2.
pub const UNSUPPORTED: &str = "not supported on Windows yet; use WSL";

/// Kind `Unsupported`, text `UNSUPPORTED`.
pub fn unsupported() -> std::io::Error;

/// How `open` opens a file beyond its `OpenOptions`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenFlags {
    /// A file the open creates gets mode 0o600.
    pub private: bool,
    /// The open refuses a symlink at the last component (O_NOFOLLOW; see `links::is_loop`).
    pub no_follow: bool,
    /// The open never waits, on a FIFO for example (O_NONBLOCK).
    pub non_blocking: bool,
}

pub fn open(options: &mut std::fs::OpenOptions, path: &std::path::Path, flags: OpenFlags) -> std::io::Result<std::fs::File>;
pub fn create_private_dir(path: &std::path::Path) -> std::io::Result<()>;
pub fn make_private_dir(path: &std::path::Path) -> std::io::Result<()>;
pub fn is_executable(meta: &std::fs::Metadata) -> bool;
pub fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> std::io::Result<bool>;
pub fn link_count(meta: &std::fs::Metadata) -> std::io::Result<u64>;
pub fn owner(meta: &std::fs::Metadata) -> std::io::Result<u32>;
pub fn read_exact_at(file: &std::fs::File, buf: &mut [u8], offset: u64) -> std::io::Result<()>;
pub fn write_all_at(file: &std::fs::File, buf: &[u8], offset: u64) -> std::io::Result<()>;
pub fn short_temp_dir() -> std::io::Result<std::path::PathBuf>;
pub fn own_group(command: &mut std::process::Command) -> std::io::Result<()>;
pub fn set_arg0(command: &mut std::process::Command, name: &std::ffi::OsStr) -> std::io::Result<()>;
pub fn exit_signal(status: &std::process::ExitStatus) -> Option<i32>;

/// What `signal_group` sends: `Probe` is signal 0, which sends nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupSignal {
    Probe,
    Term,
    Kill,
}

pub fn signal_group(signal: GroupSignal, pgid: u32) -> std::io::Result<std::process::ExitStatus>;
pub fn no_such_process(pid: u32) -> bool;
/// Frozen without a case of its own (L2): item 091's switch of `orq-cli` calls it, and the
/// locked `crates/orq-cli/tests/queue_signals.rs` pins it from then on.
pub fn hangup_ignored() -> bool;

pub mod links; // crates/orq-platform/src/links.rs
```

In `crates/orq-platform/src/links.rs` (`orq_platform::links`):

```rust
/// Why a guarded path cannot be used.
#[derive(Debug)]
pub enum Refused {
    /// The part, relative to the root with `/` between names, is a symlink.
    Link(String),
    /// Any other error, unchanged.
    Io(std::io::Error),
}
impl Refused {
    /// `<prefix>: <part> is a symlink` or `<prefix>: <error>`.
    pub fn detail(&self, prefix: &str) -> String;
}
impl From<std::io::Error> for Refused;

pub fn folders(root: &std::path::Path, below: &str) -> Result<std::path::PathBuf, Refused>;
pub fn open(options: &mut std::fs::OpenOptions, root: &std::path::Path, leaf: &str, flags: crate::OpenFlags) -> Result<std::fs::File, Refused>;
pub fn real_root(root: &std::path::Path) -> Result<(), String>;
pub fn is_loop(e: &std::io::Error) -> bool;
```

`orq_arch` is not changed by this item.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given. "Fails at RED" means against choice 9's stubs; it holds for every criterion but the control 9. Each file of `crates/orq-platform/tests/` starts with `#![cfg(unix)]`, makes its own folder under `std::env::temp_dir()` named after the test and the process id (removed first if it exists), and may use `std::os::unix` and `ps`, `mkfifo`, `/bin/sh` and `/bin/kill` itself.

### Files (`crates/orq-platform/tests/files.rs`)

1. `open_private_creates_the_file_with_mode_600`: `open(OpenOptions::new().write(true).create(true), <dir>/f, OpenFlags { private: true, ..Default::default() })` is `Ok`, and `<dir>/f`'s mode `& 0o7777` is `0o600`.
2. `open_no_follow_refuses_a_symlink_that_is_loop_names`: with `<dir>/target` a file and `<dir>/link` a symlink to it, `open` for reading with `no_follow` on `link` is `Err(e)` with `links::is_loop(&e)`; the same open with `OpenFlags::default()` is `Ok`, and with `no_follow` on `target` is `Ok`.
3. `open_non_blocking_opens_a_fifo_for_reading_at_once`: on a FIFO made with `mkfifo`, `open` for reading with `non_blocking` returns `Ok` within 5 seconds (the open runs on a thread; the test waits on a channel with `recv_timeout`).
4. `private_folders_have_mode_700`: `create_private_dir(<dir>/a)` is `Ok` and `a`'s mode is `0o700`; a second call is `Err` of kind `AlreadyExists`; `create_private_dir(<dir>/b/c)` with no `b` is `Err` of kind `NotFound`; a folder made `0o755` gets `0o700` from `make_private_dir`.
5. `is_executable_reads_any_execute_bit`: a file at modes `0o644`, `0o600`, `0o744`, `0o610`, `0o601` gives `false`, `false`, `true`, `true`, `true`.
6. `file_identity_link_count_and_owner_come_from_the_metadata`: with `a`, its hard link `b` and another file `c` (`symlink_metadata` of each), `same_file(a, b)` is `Ok(true)`, `same_file(a, c)` is `Ok(false)`, `link_count(a)` is `Ok(2)`, `link_count(c)` is `Ok(1)`, and `owner(c)` is `Ok` of `MetadataExt::uid` of `c`.
7. `positional_reads_and_writes_leave_the_cursor`: on a file holding `hello world`, opened for reading and writing, `write_all_at(file, b"HE", 0)` and `read_exact_at(file, 5 bytes, 6)` give `world`; the file's `stream_position()` is still 0; the file holds `HEllo world`; `read_exact_at` of 2 bytes at 10 is `Err` of kind `UnexpectedEof`.
8. `the_short_temp_folder_is_the_canonical_tmp`: `short_temp_dir()` is `Ok(p)`, and `p` equals the path `fs::canonicalize("/tmp")` returns (the test unwraps that call).
9. `unsupported_is_the_wsl_refusal` (control): `UNSUPPORTED` equals `not supported on Windows yet; use WSL`; `unsupported()` has kind `Unsupported` and displays as `UNSUPPORTED`.

### Processes (`crates/orq-platform/tests/process.rs`)

Helper `pgid_of(pid)`: `ps -o pgid= -p <pid>`, trimmed, as a number. Helper `Reaped`: holds a spawned `Child`; on drop, only when `try_wait()` shows the child still running, it runs `/bin/kill -s KILL -- -<pid>` itself (not `signal_group`, which is a stub at RED), then `child.kill()` (in case the child has no group of its own), ignores both results, and waits for the child, so a failing assertion leaves no `sleep` running. Criteria 10 and 11 hold their child in it.

10. `own_group_makes_the_child_a_group_leader_that_kill_ends`: `/bin/sh -c 'sleep 30'`, stdin null, after `own_group(&mut command)` is `Ok`, spawns with `pgid_of(pid) == pid`; `signal_group(GroupSignal::Kill, pid)` is `Ok` with success; after `wait`, `exit_signal(&status)` is `Some(9)`.
11. `term_reaches_every_member_and_the_probe_then_finds_the_group_empty`: `/bin/sh -c 'sleep 30 & wait'` in its own group; after 200 ms, `signal_group(Probe, pid)` succeeds and `signal_group(Term, pid)` succeeds; `exit_signal` of the waited status is `Some(15)`; within 5 seconds `signal_group(Probe, pid)` stops succeeding (the background `sleep` got TERM too).
12. `no_such_process_is_true_only_for_a_pid_that_ended`: for the pid of `/bin/sh -c 'exit 0'`, spawned and waited, `no_such_process` is `true`; for the test's own pid and for pid 1 it is `false`.
13. `set_arg0_names_the_program_and_an_exit_code_is_no_signal`: `/bin/sh -c 'printf %s "$0"; exit 3'` after `set_arg0(&mut command, OsStr::new("orq-named"))` is `Ok` prints exactly `orq-named`, exits with code 3, and `exit_signal` of its status is `None`.

### Links (`crates/orq-platform/tests/links.rs`)

14. `folders_and_open_refuse_a_symlink_below_the_root`: `links::folders(root, "a/b")` is `Ok(root/a/b)` and makes the folders; with `root/l` a symlink to a folder, `folders(root, "l/b")` is `Err(Refused::Link("l"))` whose `detail("cannot write x")` is `cannot write x: l is a symlink`; with `root/a/f` a dangling symlink, `links::open(write and create, root, "a/f", OpenFlags::default())` is `Err(Refused::Link("a/f"))` and the link's target is not created.
15. `open_passes_its_flags_and_real_root_refuses_a_linked_root`: `links::open(write and create, root, "f", OpenFlags { private: true, .. })` makes `root/f` with mode `0o600`; `real_root` of a missing path and of `root` is `Ok(())`; of `root/r`, a symlink to `root`, it is `Err("<root/r> is a symlink")` (the path as `display` shows it).

The case count, by file: `files.rs` 9 (criteria 1 to 9), `process.rs` 4 (10 to 13), `links.rs` 2 (14 and 15): 15 cases. At RED, 14 fail and 1 passes (the control 9).

### Locked cases changed in place

None. No existing test file changes.

### Locked cases the change could affect

None is expected to fail (facts 6 and 9, and the pre-RED gate):
- `crates/orq-arch/tests/blueprint.rs`: `every_crate_follows_the_blueprint` reads the new layer and crate; `orq-platform` depends on no workspace crate and on `libc` (a target-specific dependency, which the check counts), which its layer's `external` lists; the agent and journal adapters' new dependency is in `support`, which `adapters` now lists. The fixture cases do not read the real blueprint.
- `crates/orq-arch/tests/sources.rs`: `no_product_crate_has_tests_in_src` reads `crates/orq-platform/src` (it exists from the RED, with no test); `the_core_layer_sources_are_pure` does not read it.
- item 084's `every_crate_root_holds_the_panic_block` (`crates/orq-arch/tests/crate_roots.rs:162-205`, on main since 67b4c25): it finds `orq-platform` through the blueprint and `cargo metadata`, the crate has a lib root from the RED, and that root holds item 075's block among its leading inner attributes (choices 8 and 9). The case's two fixture cases (`crate_roots.rs:95-160`) do not read the workspace.
- item 083's `windows_core_job_runs_the_core_tests` (`crates/orq-arch/tests/windows_ci.rs`, which item 083 adds before this item): choice 12 keeps the job's `run: cargo test -p orq-core --locked` line and adds no `continue-on-error`.
- item 085's `crates/orq-cli/tests/json_snapshots.rs` (on main since 5eecda4): it runs `orq status`, `pending`, `report` and `answer` with `--json` and compares their bytes with golden files; `orq answer` writes through the journal's `links::open` (`crates/orq-adapter-journal/src/answers.rs:160`), which this item moves with the same Unix calls and texts, so no golden file changes.
- every locked case of `orq-adapter-agent` and `orq-adapter-journal`, and the `orq-cli` cases that write through them (fact 6): the moved `links` code is the same on Unix but for `pub`, the header and the `flags` argument, which callers pass as `OpenFlags::default()`.
- `crates/orq-cli/tests/closed_streams.rs:309-327`: `crates/orq-cli/src/main.rs` does not change.
- `crates/orq-adapter-item-files/tests/item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Lane:` and `Area:` are valid, its card is complete, and it has no `Fixes release:` line (checked at 5eecda4: `cargo test -p orq-adapter-item-files --locked` passes with this file and item 091's in `docs/items/`, beside items 083, 084, 085 and 086's, and the ADR-011 amendment in `docs/adr/`).

Which case covers which rule's boundary (red.md's "two cases per rule"):
- private files and folders: 1 and 4 (a created file, a folder, an existing one, a missing parent, a mode reset), with 15 through `links::open`;
- no-follow and non-blocking opens: 2 (a link refused, the same open without the flag, the flag on a plain file) and 3;
- metadata: 5 (each execute bit alone, none) and 6 (same file, other file, 1 and 2 links, owner);
- positional I/O: 7 (write, read, cursor kept, short read);
- processes: 10 and 11 (KILL and TERM, a leader and a member, probe alive and empty), 12 (ended, own, unreachable pid), 13 (argument zero, exit code against signal);
- symlink refusal: 14 and 15 (a linked folder part, a dangling linked leaf, flags passed through, a linked root, a missing root).

## Limits and open points for later items (not tested here)

- L1: the Windows arms are compiled, never run: no CI job runs a test on Windows. The Windows check of the crate (choice 12) catches a Windows arm that does not compile. A test that runs on Windows comes with stage 2.
- L2: `hangup_ignored` is frozen without a case of its own, and nothing in this item calls it, so this item's lock does not pin its Unix arm. Its result depends on how the test process was started (a test run under `nohup` inherits SIGHUP ignored), which a case in this crate cannot set without re-running the test binary. Item 091 makes `orq-cli` call it (its choice 4), and from then the locked `crates/orq-cli/tests/queue_signals.rs` (`nohup`) pins it through `orq queue`.
- L3: `signal_group` and `no_such_process` keep running `/bin/kill` by its path, as today: a system without `/bin/kill` fails the same way it does now. Item 078's command runner may replace them.
- L4: the four probes of choice 5 answer a value on Windows; a caller cannot tell "not supported" from "no". Every caller's other step refuses first on Windows (item 091), so no run reaches a probe there; that refusal does not always name WSL (item 091, L6: `orq run --notify=<path>` refuses on the path's form first).
- L5: this item leaves the other sites of fact 1 in the adapters and `orq-cli`, and `libc` in two adapters' manifests (item 091). Until then `/bin/kill` is written in `orq-platform` and in three adapters (choice 13).
- L6: the interface is shaped on POSIX, so stage 2 is expected to change some signatures, not only the Windows arms: `signal_group` returns the `ExitStatus` of `/bin/kill` (kept because `crates/orq-adapter-journal/src/slots.rs:120-124` prints its code three ways, which locked cases pin), `owner` returns a uid, `exit_signal` returns POSIX numbers, and `GroupSignal` names POSIX signals. A Job Object port has no kill status and no uid.
- L7: two Unix path assumptions compile on Windows and are outside this item and item 091's scan: `crates/orq-adapter-journal/src/slots.rs:196` (`dir.starts_with('/')`) and `crates/orq-cli/src/main.rs:891` (`path.starts_with('/')`) refuse every Windows absolute path. Before stage 2 nothing runs them on Windows; a later path item, beside item 083's, decides.

## Expected size

15 new test cases (criteria 1 to 15) and no locked case changed: 15, under the caps of 24 and 40. At RED, 14 fail and 1 passes (the control 9).

Product lines (non-test code), apportioned from the prototype (fact 7) and to be measured by the pre-RED gate: `orq-platform` about 451 (`src/lib.rs` 317, `src/links.rs` 118 plus about 4 for `folders`' Windows arm, `Cargo.toml` 12), `Cargo.lock` about 14 (12 at RED, 2 in the GREEN), the blueprint 9, two manifests 2, the `links` callers about 20, CI 2 and docs about 11 (the architecture page about 5, ADR-011, its amendment's implementation line and README 1 each, spec-06 2): about 509 added, about 733 at 1.44x, under the 1,000-line split rule (recounted at 5eecda4: 451 + 14 + 9 + 2 + 20 + 2 + 11 = 509; 509 x 1.44 = 733.0). The ADR-011 amendment itself and its `docs/README.md` row are committed on main before the RED (Process) and are not counted. The whole of P3 was about 728 (1,048 at 1.44x), which is why it splits (choice 2). Removed: the two `links.rs` copies, 214 lines. Tests: about 340 lines (`files.rs` 176, `process.rs` 88 plus about 4 for the `Reaped` guard, `links.rs` 74), for information only.
