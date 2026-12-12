# Item 074: orq-arch refuses a dependency inside a layer, and checks the core's sources and where tests live (architecture guardrails)

Area: arch

A new behavior of the architecture tests, not a fix of shipped behavior. Today `orq-arch` accepts any dependency between two crates of the same layer: its judge lets a dependency through when the target's layer is the crate's own (`crates/orq-arch/tests/blueprint.rs:153-155`, `t == owner`). So nothing stops one adapter from depending on another, although ADR-011 counts on it (`docs/adr/adr-011.md:34`: "planned item 074 makes `orq-arch` refuse adapter-to-adapter dependencies"). Nothing checks the core's sources either. Its "no crates.io dependency" rule exists (`architecture/blueprint.toml:13`, checked at `crates/orq-arch/tests/blueprint.rs:164-172`), and the only source check of print macros covers `orq-cli`'s `main.rs` and `pending.rs` (`crates/orq-cli/tests/closed_streams.rs:309-327`, item 063). So a `std::fs`, `std::process` or `println!` in `orq-core` would pass CI, while ADR-012 says "The core stays pure. It gains no dependency on serde, the file system, processes or the environment" (`docs/adr/adr-012.md:26`). This item makes the rule general: a crate may use a crate of its own layer only when its layer lists itself in `may_depend_on`, and no layer does. It adds a scan of the core's sources for the standard library's outside-reaching modules, clocks and print macros. It also adds a scan of every product crate's `src/` for tests, which the Shipcraft lock cannot see there. The workspace already complies with all three (Measured, facts 2 to 4). So no product crate changes; the new rules are proven on fixtures, and the real workspace runs as controls.

Status: draft by Claude for the RED, revised after three contract reviews. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, with a RED and a GREEN. AGENTS.md's mechanical lane is for "one that changes no behavior (text, config, data, content, a rename, docs)". This item changes what `orq-arch`, the CI gate of ADR-004, refuses. The judge returns no message today for an adapter that depends on another adapter, and must return one after (criteria 1 and 2 fail at the base). The two scans are new judges whose fixture cases fail against their stubs (criteria 3 and 6). The real-workspace cases pass before and after (criteria 5 and 7, and the locked `every_crate_follows_the_blueprint`), because the workspace complies (facts 2 to 4). In the mechanical lane, the scans would be written beside tests that never failed. That would prove nothing about whether they detect anything, and the lock exists to prove that.
- choice 2: the judges move from the test file to `crates/orq-arch/src/lib.rs`. `Layer` and `violations` live in `crates/orq-arch/tests/blueprint.rs` today (11-16 and 107-176). The RED locks that file, and the GREEN may never edit a locked file (AGENTS.md; `.shipcraft/briefs/green.md`). So the RED moves `Layer` (its fields made `pub`) and `violations` (made `pub`) into `crates/orq-arch/src/lib.rs` unchanged, and `blueprint.rs` imports them. That moved code is the RED's stub for `violations`: it keeps today's logic, so the 8 locked cases of `blueprint.rs` still pass at the RED, and the GREEN changes it in `src/`. The readers stay in the test file: `repo_root`, `read_table`, `strings`, `layers`, `dependencies_from_metadata` and `workspace_crates` (18-105). They panic on a bad file, which is fine in a test and not in a library that a later item may hold to "no `unwrap`, `expect` or `panic` outside tests". So `toml` and `serde_json` stay dev-dependencies (`crates/orq-arch/Cargo.toml:8-10`), and no `Cargo.toml` or `Cargo.lock` changes. Earlier REDs changed helpers in locked test files and left the case bodies alone (item 067, `docs/items/item-067-write-set.md:265`; item 054, `docs/items/item-054-human-minutes.md:491`, "Only its helpers change"), and the lock records the file's new hash. If `shipcraft red` still refuses the move, the RED stops and reports; the fallback is a mechanical commit of the move alone on main, by the orchestrating session, before a new RED.
- choice 3: the rule inside a layer is general, not an adapters special case. A dependency whose layers are exactly the crate's own layer is allowed only when that layer lists itself in `may_depend_on`. In every other case, each layer of the dependency must be listed, the own layer included (the `t == owner` shortcut goes). No layer lists itself in the blueprint (`architecture/blueprint.toml:12`, 18, 23, 28), so the rule refuses a dependency inside every layer: an adapter on an adapter, and also a second core crate or a second entry crate on the first. The blueprint's data does not change. The refusal has its own text with its own `Fix:` (Frozen interface). The rule is recorded in the ADR-004 amendment of choice 12. The cross-layer and external texts stay byte for byte, because locked cases assert them (`crates/orq-arch/tests/blueprint.rs:228-229`, 237, 245, 281, 292 and 309).
- choice 4: ADR-011's support layer is left to item 077, which creates its crate. This item adds no layer and no blueprint key. With choice 3, item 077 needs no change to `orq-arch`: it adds `[layers.support]` with `may_depend_on = []`, which the existing cross-layer check already enforces as "depends on nothing in the workspace" (`docs/adr/adr-011.md:34`), and lists `support` in the `may_depend_on` of `adapters` and `entry`. Item 080 lists it for `app` too (`docs/adr/adr-012.md:39`). The support crate's sources get the scan of choice 7, because it is not in the `tooling` layer. They do not get the core scan of choice 5, which is the point of that layer. Under choice 3, a support crate placed in the `adapters` layer and used by other adapters would fail the locked `every_crate_follows_the_blueprint`, so item 077 must give it its own layer, as ADR-011 says.
- choice 5: the core purity check is a scan of the sources of the crates in the blueprint's layer `core`. The other half, "no external crate", already exists (`architecture/blueprint.toml:13`; `crates/orq-arch/tests/blueprint.rs:164-172`) and does not change. The scan refuses the modules `std::env`, `std::fs`, `std::io`, `std::net`, `std::os`, `std::process` and `std::thread`, the clocks `std::time::Instant` and `std::time::SystemTime`, and the macros `dbg!`, `eprint!`, `eprintln!`, `print!` and `println!`. It allows what the core uses today (fact 3): `std::time::Duration` (7 imports), `std::path` (18 uses, values only), `std::fmt`, `std::collections`, `std::cell`, `std::ffi` and `std::str`, and `std::sync`, which a cancel token (planned item 081, `docs/adr/adr-012.md:30`) may need. The list follows the public decisions: ADR-012 keeps the core off "the file system, processes or the environment" (`docs/adr/adr-012.md:26`), ADR-011 bars `std::os` from it (`docs/adr/adr-011.md:24`), and ADR-004 puts the clock behind a port (`docs/adr/adr-004.md:12`). `std::net` is the same kind of outside reach. `std::io` and `std::thread` go further: `std::io` holds stdin and stdout, and `std::thread::sleep` reads the clock. Open decision (d). The core needs no exception today (fact 3). Why a text scan and not clippy: Choices, 3.
- choice 6: the layer names `core` (choice 5) and `tooling` (choice 7) are named in the test code, not marked by a new blueprint key such as `pure = true`. The blueprint's schema does not change, and a change of `architecture/blueprint.toml` data stays with items 077 and 080 (`docs/adr/adr-011.md:61`, `docs/adr/adr-012.md:36`). Open decision (b).
- choice 7: no product crate keeps a test in `src/`. Shipcraft's lock sees only `crates/*/tests/**` (`.shipcraft.toml:7`), so a `#[test]` in `src/` runs in the suite but is never locked, and a GREEN could change it. The scan covers the sources of every crate in every layer but `tooling`. `orq-arch` is left out because its own source holds the scan's needles as text. No crate has one today (fact 4). The rule is recorded in the ADR-004 amendment of choice 12.
- choice 8: the two cases of the rule inside a layer go into `crates/orq-arch/tests/blueprint.rs`. They use its helpers `layer` and `crates_of` (189-196, 205-215), and the locked `every_crate_follows_the_blueprint` (178-187) already runs the changed judge on the real workspace. The five scan cases go into a new file, `crates/orq-arch/tests/sources.rs`, with its own small blueprint and file readers.
- choice 9: the Area line is `arch`, a new name (earlier items use `cli`, `run`, `queue`, `item-files` and others, none for `orq-arch`). It shares no name with item 070 (`queue, pending, notify, cli`) or item 072 (`item-files, queue, run, cli`), and no file: item 070's branch touches no file under `crates/orq-arch`, no `Cargo.toml` and not the blueprint (fact 1). So this item may run beside item 070. Item 070's diff adds no line with a refused name to `crates/orq-core/src` (fact 1).
- choice 10: not a fix of shipped behavior, so there is no `Fixes release:` line. `shipcraft red` runs without `--fix`.
- choice 11: the GREEN's code in `crates/orq-arch/src/lib.rs` uses no `unwrap`, `expect` or `panic!` (not tested), so a later rule against them outside tests finds nothing there. The prototype needed none (fact 5).
- choice 12: the decision record. ADR-012 says items 074 and 077 change the `core`, `adapters` and `tooling` rules "under their own ADRs" (`docs/adr/adr-012.md:43`), and the blueprint asks the PR that changes it to name the ADR that covers the change (`architecture/blueprint.toml:2`, `docs/architecture.md:30`). ADR-011 covers adapter-to-adapter (`docs/adr/adr-011.md:34`) and ADR-012 the core's purity (`docs/adr/adr-012.md:26`), but no ADR covers the rule for every layer (choice 3) or tests in `src/` (choice 7). So the orchestrating session commits `docs/adr/adr-004-amendment-arch-guardrails.md` on main as a docs commit, with or before this file and before the RED, as 1687ad5 did for ADR-002 and ADR-003. It says, in substance: a crate uses a crate of its own layer only when its layer lists itself in `may_depend_on`; the core's sources reach the outside only through ports (the names of choice 5); tests live in each crate's `tests/` folder, never in `src/`; all three are checked by `orq-arch` (item 074). The GREEN's docs and the PR cite it (Behavior, "Docs"; Process).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) the adapter name. The blueprint says each adapter is "named `orq-adapter-<port or tool>`" (`architecture/blueprint.toml:16`), and ADR-011 says the support crate "has no `orq-adapter-` name" (`docs/adr/adr-011.md:34`). Neither is checked. A check that a crate named `orq-adapter-*` sits in `adapters`, and only there, would hold ADR-011's line when item 077 names its crate. This item leaves it to item 077, which picks the name (`docs/adr/adr-011.md:67`).
- (b) choice 6: the names `core` and `tooling` are in the test code. A blueprint key would let a later layer opt in, at the cost of a schema change.
- (c) the scan's limits (L1 to L4): it guards against accident, not against a deliberate escape. Review keeps the rest.
- (d) choice 5: `std::io` and `std::thread` are refused beside the file system, processes, the environment, `std::os`, `std::net` and the clock.
- (e) choice 12: the ADR-004 amendment is written under the 2026-12-11 autonomy, before the RED. Victor may reword or reverse it; a reversal of a rule takes a later item.

The file is `docs/items/item-074-arch-guardrails.md`, so the branch is `item/074-arch-guardrails`. Run it with plain `orq run`, or with a queue entry without `--draft`, from main at 1687ad5 or later, once this file and the ADR-004 amendment (choice 12) are committed there. It may run beside items 070 and 072 (choice 9).

Sources:
- AGENTS.md (the Shipcraft block: the lanes, about 40 new cases, locked tests, the RED and GREEN sessions; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine) and `green.md` (never edit a locked file), `.shipcraft.toml:7` (`test_globs`).
- ADR-004 (`docs/adr/adr-004.md:16`: the blueprint is enforced by architecture tests in CI; "Lint messages state the fix"), ADR-011 (`docs/adr/adr-011.md:24`, the core has no OS-specific code; :34, the support layer and this item; :67, the support crate's name), ADR-012 (`docs/adr/adr-012.md:26`, the core stays pure; :38-43, the blueprint change of item 080).
- `architecture/blueprint.toml` (the comment 5-7, `core` 9-13, `adapters` 15-18, `entry` 20-23, `tooling` 25-28), `docs/architecture.md` (3, the layer table 7-12, the rules 20-26).
- Code read at 1687ad5:
  - `crates/orq-arch/tests/blueprint.rs`: the module comment 1-2, `use` lines 4-9, `Layer` 11-16, `repo_root` 18-23, `layers` 46-66, `dependencies_from_metadata` 73-90 (dev-dependencies left out at 84), `workspace_crates` 92-105, `violations` 107-176 (the target check 151-163, `t == owner` at 155, the external check 164-172), `every_crate_follows_the_blueprint` 178-187, `layer` 189-196, `fixture` 198-203, `crates_of` 205-215, the 7 fixture cases 217-310;
  - `crates/orq-arch/src/lib.rs:1-3` (only a module comment), `crates/orq-arch/Cargo.toml:8-10` (dev-dependencies `serde_json` and `toml`, no dependencies);
  - `crates/orq-arch/tests/clippy_bans.rs` (item 057; it does not change);
  - `crates/orq-core/Cargo.toml` (no dependency), `crates/orq-core/src` (30 files, fact 3), `crates/orq-core/src/pending.rs:449` (`evidence.is_file`, a port call, L1).

## Discovery card

- Problem:
  - `orq-arch` accepts a dependency between two crates of one layer (`crates/orq-arch/tests/blueprint.rs:155`). An adapter could depend on another adapter, and the copied `links.rs` files ADR-011 describes (`docs/adr/adr-011.md:20`) invite exactly that shortcut. ADR-011's plan for the support layer assumes this item refuses it (`docs/adr/adr-011.md:34`).
  - Nothing checks that `orq-core` stays pure (`docs/adr/adr-012.md:26`). Only its external crates are checked, so a `std::fs::read` or `std::env::var` in the core passes CI.
  - A `#[test]` in a crate's `src/` runs, but Shipcraft's lock never sees it (`.shipcraft.toml:7`).
- Success signal, on fixtures and on the real workspace:
  - a fixture adapter that depends on another adapter gets exactly one message, with its own `Fix:`; a fixture layer that lists itself lets its crates depend on each other (criteria 1 and 2);
  - a fixture core file using `std::fs`, a grouped `std::{env}`, `std::time::{Instant}` or `println!` is refused once per name, while `std::time::Duration`, `std::path`, `std::iter`, `std::ops`, `writeln!` and comments pass (criteria 3 and 4);
  - the real `orq-core` sources pass the scan, and no product crate has a test in `src/` (criteria 5 and 7), and the locked `every_crate_follows_the_blueprint` still passes with the stricter judge;
  - adding `orq-adapter-git` to `orq-adapter-notify`'s dependencies, or `std::env::var_os` to a core file, fails CI with the message and its fix (fact 5).
- Out of this item:
  - the support layer and its crate (item 077), and the `app` layer (item 080): choice 4;
  - a name check for `orq-adapter-*` (open decision (a));
  - file system calls through `Path` methods, aliases, string literals and block comments (L1 to L4);
  - moving `blueprint.rs`'s readers into the library, or a shared test kit (L5).
- Process:
  - Before the RED, the orchestrating session commits this file and the ADR-004 amendment of choice 12 (`docs/adr/adr-004-amendment-arch-guardrails.md`) on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with this file in `docs/items/`.
  - The RED starts from main at 1687ad5 or later. It re-reads `crates/orq-arch/tests/blueprint.rs` and `crates/orq-arch/src/lib.rs`; if either changed after 1687ad5, it stops and reports.
  - The RED moves `Layer` and `violations` (choice 2): it deletes them from `crates/orq-arch/tests/blueprint.rs` (11-16 and 107-176), adds `use orq_arch::{Layer, violations};` before `use toml::Table;` (9), and writes them in `crates/orq-arch/src/lib.rs` after its module comment, unchanged but for `pub` on the struct, its three fields and the function, with the `use std::collections::{BTreeMap, BTreeSet};` they need. It changes no other line of `blueprint.rs`, and no locked case's body. It adds the stubs `core_purity_violations` and `unit_test_violations`, each returning `Vec::new()`, with parameter `_sources` (AGENTS.md: a stub's unused argument takes a leading `_`). The GREEN names it `sources`; a parameter's name is not part of the interface.
  - The RED adds criteria 1 and 2 at the end of `crates/orq-arch/tests/blueprint.rs`, and writes `crates/orq-arch/tests/sources.rs` with criteria 3 to 7. It changes no other test. If it cannot, it stops and reports.
  - At RED, criteria 1, 2, 3 and 6 fail. Criteria 4, 5 and 7 are controls and pass with the stubs. All 9 locked cases of `orq-arch` pass (8 in `blueprint.rs`, `every_crate_follows_the_blueprint` among them, and 1 in `clippy_bans.rs`). If a control fails, another criterion passes, or a locked case fails, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`, choice 10), and commits the tests, the moved code, the stubs and the lock in one commit, `test: RED for item 074`.
  - The GREEN changes `violations` (choice 3), writes the two scans (Behavior), edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. The orchestrating session names `architecture/blueprint.toml` and `docs/architecture.md` in the GREEN's prompt. The PR names the decisions that cover the blueprint's comment change (`architecture/blueprint.toml:2`): ADR-011 (`docs/adr/adr-011.md:34`) for adapters, ADR-012 (`docs/adr/adr-012.md:26`) for the core's purity, and the ADR-004 amendment (choice 12) for the rule in every layer and for tests in `src/`.

## Measured for this item

1. The base and item 070. Drafted at 1687ad5. Item 070's branch (`item/070-pending-notices`, at 0e53cbb, its worktree clean) changes no file under `crates/orq-arch`, no `Cargo.toml` and not `architecture/blueprint.toml`. Its diff adds 155 lines to `crates/orq-core/src`, none with a `std::` path, a print macro or `dbg!`, and adds no `#[test]` or `#[cfg(test)]` to any crate's `src/`. So item 070 merging first or second changes none of this item's results. Item 070 has since merged (b9ae024): there, `crates/orq-arch` and `architecture/` are as at 1687ad5, `crates/orq-core/src` still holds none of the refused names, and no `crates/*/src` outside `orq-arch` holds a test marker (grep).
2. The workspace's dependencies, from `cargo metadata --no-deps` (normal and build, as `dependencies_from_metadata` reads them): each of the seven adapters depends on `orq-core` only in the workspace (externals: `libc` and `serde_json` for agent and journal, `serde_json` for github, `serde_json` and `toml` for item-files and shipcraft, none for git and notify); `orq-cli` on `orq-core` and the seven adapters (externals `serde_json` and `signal-hook`); `orq-core` on nothing; `orq-arch` on nothing (dev: `serde_json`, `toml`). No crate depends on a crate of its own layer.
3. The core's standard library use, the occurrences of every `std::` path in `crates/orq-core/src` (30 files, `pr/` and `pr/journaled/` included): `std::fmt` (25, with `Debug`, `Display`, `Formatter`, `Result` and `Write`), `std::path` (18, with `Path`), `std::time::Duration` (7), `std::collections` (3), `std::str::from_utf8` (2), `std::cell::RefCell` (1) and `std::ffi::OsString` (1). One group directly after `std::`: `crates/orq-core/src/draft.rs:6-10`, `use std::{ fmt, path::{Path, PathBuf}, time::Duration, };`, with nothing refused in it (its uses are counted above). The other groups sit under a module, `std::collections::{…}` once (`crates/orq-core/src/queue.rs:3`) and `std::path::{Path, PathBuf}` in 14 files, and name nothing refused. Four bodies follow `-> std::fmt::Result {` (`crates/orq-core/src/slots.rs:54`, `pack.rs:47`, `shipped_fix.rs:141`, `item_lock.rs:66`); they are not groups (Behavior). No `std::env`, `fs`, `io`, `net`, `os`, `process` or `thread`, no `Instant` or `SystemTime`, no print macro or `dbg!`, and no `/* */` comment or `//` inside a string literal. The words `process` and `env` appear only in comments and messages (for example `crates/orq-core/src/draft.rs:271`), never after `std::`.
4. Tests in `src/`: none. No `#[test]` or `#[cfg(test)]`, in any spacing, in the 49 `.rs` files under `crates/*/src` outside `orq-arch`.
5. A prototype, built in a scratch copy of 1687ad5 with its own target folder and deleted afterwards. It ran the first draft of the scan, before review: there, a group was any `{` after a `std::` path, and its items were single words. The review fixed both (Behavior), added `time::SystemTime` to criterion 3's `src/b.rs` (13 messages, not 12) and a `fmt` body to criterion 4's `src/e.rs`. Those changes were traced by hand against the revised rules, not rerun; the RED's run is their check:
   - the RED state (the moved code, the stubs, criteria 1 to 7): criteria 1, 2, 3 and 6 fail, criteria 4, 5 and 7 pass, and the 8 locked `blueprint.rs` cases and `clippy_bans.rs` pass; `cargo fmt` and `cargo clippy -p orq-arch --all-targets --locked -- -D warnings` are clean;
   - the GREEN state: all 16 `orq-arch` cases pass (10 in `blueprint.rs`, 1 in `clippy_bans.rs`, 5 in `sources.rs`), fmt and clippy are clean, and the code uses no `unwrap`, `expect` or `panic!`;
   - with `orq-adapter-git` added to `crates/orq-adapter-notify/Cargo.toml`, `every_crate_follows_the_blueprint` fails with criterion 1's text for `orq-adapter-notify` (layer `adapters`) and `orq-adapter-git`; with `fn _x() { let _ = std::env::var_os("X"); }` appended to `crates/orq-core/src/pr/item.rs`, criterion 5 fails with criterion 3's text for that file and `std::env`.
6. Sizes after `cargo fmt`, in the prototype: `crates/orq-arch/src/lib.rs` grows from 3 lines to 91 at the RED (88 added, 80 of them moved) and to 231 at the GREEN (147 added, 7 removed). `crates/orq-arch/tests/blueprint.rs` loses 78 lines (moved) and gains 65 (criteria 1 and 2 and two helpers). `crates/orq-arch/tests/sources.rs` is 192 lines.

## Choices

1. Why not the mechanical lane (choice 1). The workspace complies, so the real-workspace cases pass before and after. But `violations` returns a message it does not return today, and the two scans are new judges. Without fixture cases that fail first, nothing shows the judges can refuse anything, which is what the lock proves.
2. Why the layer names in the test code, not a blueprint key (choice 6). A key such as `pure = true` changes the blueprint's schema and its readers in two test files (L5), for two layers that do not change. Items 077 and 080 already edit the blueprint's data; a key can come with a layer that needs it.
3. Why a text scan and not clippy (choice 5). Clippy could hold the core on resolved paths: a `#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]` block, as `orq-cli` has (`crates/orq-cli/src/main.rs:3-8`, pinned by `crates/orq-cli/tests/closed_streams.rs:309-327`), and `disallowed-types` and `disallowed-methods`. That closes L1 and most of L2. But clippy runs only in GitHub's `lint` job (AGENTS.md), not in the suite, the hook or `shipcraft ci`, and a clippy setting cannot be locked as a failing case: the RED's fixtures can. The scan runs wherever the suite runs. A clippy layer can be added later beside it; this item does not.
4. Why an ADR-004 amendment (choice 12). ADR-012:43 asks for one, and the blueprint's PR rule (`architecture/blueprint.toml:2`) needs a record to name. A docs commit before the RED costs a few lines; a record after the merge would leave the PR naming none.

## Behavior

### `violations` (`crates/orq-arch/src/lib.rs`, moved by the RED)

Everything as today (`crates/orq-arch/tests/blueprint.rs:107-176`), in the same order, but for a dependency `d` of a crate `c` when `d` is a workspace crate (a key of `crates`) and `c` is in exactly one layer `L`:
- when `d`'s layers are exactly `[L]` and `L`'s `may_depend_on` does not list `L`: one message, the own-layer text (Frozen interface), and no other message for `d`;
- otherwise: the cross-layer text, unchanged, when some layer of `d` is not in `L`'s `may_depend_on`. `L` itself counts only when listed (the `t == owner` shortcut at 155 goes). A `d` in no layer gives no message here, as today: the crate check reports it.

The checks of the layers' lists, of a crate in zero or several layers, and of external crates do not change, nor do their texts.

### `core_purity_violations` (`crates/orq-arch/src/lib.rs`)

Input: `(path, text)` pairs. Output: for each pair in input order, one message per name below that the text uses, in the order of this list: `std::env`, `std::fs`, `std::io`, `std::net`, `std::os`, `std::process`, `std::thread`, `std::time::Instant`, `std::time::SystemTime`, `dbg!`, `eprint!`, `eprintln!`, `print!`, `println!`. A name used several times in one file gives one message.

The scan reads the code text: each line of `text` loses everything from its first `//` (line comments, doc comments and trailing comments), the lines are joined with line breaks, and each run of whitespace is dropped when a character on either side of it is not a letter, digit or `_`, and becomes one space otherwise. So `std :: net` reads `std::net`, a `use std::{` group spread over lines reads as one, and `&mut std::fs` keeps its space before `std`.

In the code text:
- a module `m` of the list is used when `std::m` appears with no letter, digit or `_` right before `std` or right after `m` (so `std::os::unix::fs` uses `std::os` and not `std::fs`, and `std::iter` and `std::ops` use nothing), or when a group gives a path that is `std::m` or starts with `std::m::`;
- a clock `k` (`Instant`, `SystemTime`) is used when `std::time::k` appears with the same boundaries, or when a group gives a path that is `std::time::k` or starts with `std::time::k::`;
- a group is a `{` that comes right after `::`, where the text before that `::` is the path `std` or `std::` and a path of letters, digits, `_` and `::`, `std` having no letter, digit or `_` right before it, up to its matching `}`. That path is the group's prefix. Its items are the parts between its own top-level commas. Each item starts with a path of letters, digits, `_` and `::` (an `as` alias after it is ignored) and gives the path `<prefix>::<item path>`. When the item goes on with `::{…}`, that inner group's prefix is `<prefix>::<item path>`, and its items give paths in turn, at any depth. A `{` after anything else is not a group: a function body after `-> std::fmt::Result`, or the `"{}"` of a `write!`, names nothing. So `use std::{collections::BTreeMap, env};` gives `std::collections::BTreeMap` and `std::env` and uses `std::env`; `use std::{fmt, time::Instant};` and `use std::time::{Duration, Instant};` each use `std::time::Instant`; `use std::{os::unix::fs};` uses `std::os` and not `std::fs`; and `crates/orq-core/src/draft.rs:6-10` gives `std::fmt`, `std::path`, `std::path::Path`, `std::path::PathBuf` and `std::time::Duration`, none of them refused;
- a macro is used when its text (with its `!`) appears with no letter, digit or `_` right before it (so `eprintln!` is not `println!`, and `writeln!` is nothing).

### `unit_test_violations` (`crates/orq-arch/src/lib.rs`)

Input: `(path, text)` pairs. Output: for each pair in input order, up to two messages: `#[cfg(test)]` when the code text (as above) holds `cfg(test)`, then `#[test]` when it holds `#[test]`.

### Docs (in the GREEN commit)

- `crates/orq-arch/src/lib.rs`'s module comment says the library holds the judges and the tests in `tests/` read the blueprint, the manifests and the sources.
- `architecture/blueprint.toml:6` becomes, exactly: "# `may_depend_on` lists the layers whose crates a crate of this layer may use; a layer lists itself to let its crates use each other (item 074)." Nothing else in that file changes.
- `docs/architecture.md:3`: "read it and every crate manifest" becomes "read it, every crate manifest and the crates' sources".
- `docs/architecture.md`, after the rule at line 23, three rules:
  - `- A crate uses a crate of its own layer only when its layer lists itself in `may_depend_on`. No layer does, so no adapter depends on another adapter (item 074, ADR-011, the ADR-004 amendment).`
  - `- The core's sources use no `std::env`, `std::fs`, `std::io`, `std::net`, `std::os`, `std::process` or `std::thread`, no `std::time::Instant` or `std::time::SystemTime`, and no print macro or `dbg!`: the core reaches the outside only through ports (item 074, ADR-012, the ADR-004 amendment).`
  - `- Tests live in each crate's `tests/` folder, never in `src/`, where the Shipcraft lock would not see them (item 074, the ADR-004 amendment).`

## Limits and open points for later items (not tested here)

- PR 121 review, Blocking 1: absolute `::std` groups and paths must be refused like `std`; a leading `::` before `std` counts as `std` under the Behavior rule.
- L1: `Path` methods that touch the file system (`exists`, `is_file`, `canonicalize`, `metadata`, `read_dir`) are not refused: they name no `std::fs`. A text method-name ban would also refuse the port call `evidence.is_file(&path)` (`crates/orq-core/src/pending.rs:449`), which calls the port trait's own `is_file` (`pending.rs:160`). A check on resolved paths, such as clippy's `disallowed-methods`, would not (Choices, 3).
- L2: aliases and globs escape the scan: `use std as s;`, `use std::time; time::Instant::now()`, a glob over a parent of a refused name (`use std::*;`, `use std::time::*;`, `use std::{time::*};`, found by the independent check of #121), or a macro that expands to a refused path. A glob directly over a refused module (`use std::fs::*;`) is refused.
- L3: string literals and `/* */` comments are read as code, so a refused path inside them counts, and a `//` inside a string literal cuts the rest of that line. `orq-core/src` has neither today (fact 3); a later false refusal is fixed by rewording the text.
- L4: `cfg(any(test, …))`, `cfg_attr(test, …)` and doctests in `///` comments (the scan drops those lines) are not seen as tests in `src/`. Doctests run in the suite and the lock does not see them either (`.shipcraft.toml:7`). No crate has a fenced code block in a `///` comment in `src/` today.
- L5: `blueprint.rs` and `sources.rs` each read the blueprint with their own code (about 20 lines in `sources.rs`). Moving the readers into the library would need errors in place of panics (choice 2). A shared test kit is left to a later item.
- L6: item 077 adds the support layer by editing the blueprint only (choice 4). If it wants its crate checked like the core, or a name rule (open decision (a)), it adds that to `orq-arch` itself.
- L7: both scans read only `crates/<name>/src`. A crate's `build.rs`, `benches/` and `examples/` are not scanned, and the core's compile-time `env!`, `option_env!`, `include_str!` and `include_bytes!` are not refused. Only `crates/orq-cli/build.rs` exists today (in the `entry` layer, so the core scan would not cover it anyway); no crate has `benches/` or `examples/`, and `crates/orq-core/src` uses none of those macros.

## Frozen interface

New in `crates/orq-arch/src/lib.rs`, at `orq_arch`'s top level:

```rust
/// One layer of `architecture/blueprint.toml`.
pub struct Layer {
    pub crates: BTreeSet<String>,
    pub may_depend_on: BTreeSet<String>,
    /// `None`: no limit on crates.io dependencies.
    pub external: Option<BTreeSet<String>>,
}

/// Moved from `tests/blueprint.rs`. `layers`: layer name to layer. `crates`: crate name to the
/// package names of its normal and build dependencies. One message per fault, each with its fix.
pub fn violations(
    layers: &BTreeMap<String, Layer>,
    crates: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String>;

/// Item 074: `(path, text)` of each source file of a core crate; one message per file and per
/// outside-reaching name it uses.
pub fn core_purity_violations(sources: &[(&str, &str)]) -> Vec<String>;

/// Item 074: `(path, text)` of each source file of a product crate; one message per file and per
/// test marker it holds.
pub fn unit_test_violations(sources: &[(&str, &str)]) -> Vec<String>;
```

The texts, with `{…}` filled in:
- own layer (new): `` `{name}` (layer `{layer}`) depends on `{dependency}`, a crate of its own layer, which `{layer}` may not use. Fix: move the shared code into a layer both may use, or list `{layer}` in its own `may_depend_on` in architecture/blueprint.toml with an ADR. ``
- core purity (new): `` `{path}` uses `{what}`, which the core may not use: it reaches the outside only through ports (ADR-004, ADR-012). Fix: put the work behind a port in the core and implement the port in an adapter. ``, where `{what}` is one of the 14 names of Behavior as written there.
- test in `src/` (new): `` `{path}` has `{what}`, a test in src/, where the Shipcraft lock does not see it (.shipcraft.toml `test_globs`). Fix: move the test to the crate's tests/ folder. ``, where `{what}` is `#[cfg(test)]` or `#[test]`.
- every other text of `violations`: as at `crates/orq-arch/tests/blueprint.rs:123-126`, 132-135, 142-146, 157-162 and 167-171, unchanged.

Unchanged and called by the tests, as at 1687ad5: `blueprint.rs`'s helpers `repo_root`, `layers`, `workspace_crates`, `dependencies_from_metadata`, `layer`, `fixture`, `crates_of`, `package` and `metadata`.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given. "Fails at the base" means with the moved `violations` and the stubs of Process, and holds for every criterion but the controls (4, 5 and 7).

### Inside a layer (`crates/orq-arch/tests/blueprint.rs`, after its last case)

Fixture `layered()`, built with `layer`: `core` = `["core-a", "core-b"]`, may depend on nothing, `external` `Some(&[])`; `adapters` = `["adapter-a", "adapter-b"]`, may depend on `core`, no external limit; `shared` = `["shared-a", "shared-b"]`, may depend on `core` and `shared`, no limit; `entry` = `["cli"]`, may depend on `core`, `adapters` and `shared`, no limit. `same_layer(name, layer, dependency)` builds the own-layer text of the Frozen interface.

1. `an_adapter_depending_on_another_adapter_is_refused`. `crates_of`: `core-a` [], `core-b` [], `adapter-a` [`core-a`, `adapter-b`, `serde_json`], `adapter-b` [`core-a`], `shared-a` [], `shared-b` [], `cli` [`adapter-a`, `adapter-b`, `core-a`, `shared-a`]. `violations(&layered(), &crates)` equals exactly `[same_layer("adapter-a", "adapters", "adapter-b")]`. Fails at the base: no message.
2. `a_layer_uses_its_own_crates_only_when_it_lists_itself`. `crates_of`: `core-a` [`core-b`], `core-b` [], `adapter-a` [`core-a`], `adapter-b` [], `shared-a` [`shared-b`, `core-a`], `shared-b` [], `cli` [`shared-b`]. `violations` equals exactly `[same_layer("core-a", "core", "core-b")]`: the core refuses its own crate, and `shared`, which lists itself, does not. Fails at the base: no message.

### The sources (`crates/orq-arch/tests/sources.rs`, a new file)

Helpers: `repo_root` as in `blueprint.rs` (18-23). `layer_crates(root)` reads `architecture/blueprint.toml` with `toml` and gives each layer's name and its `crates`. `sources(root, crates)` gives every `.rs` file under `crates/<name>/src`, at any depth, for each named crate, as (its path from the repository root with `/` separators, its text), sorted by path; it panics naming the crate when `crates/<name>/src` does not exist. `impure(path, what)` and `in_src(path, what)` build the two new texts of the Frozen interface.

3. `core_sources_that_reach_the_outside_are_refused`. `core_purity_violations` of four files:
   - `src/a.rs` = `"use std::fs;\nuse std::io::Write;\n\nfn f() {\n    std::fs::read(\"x\").ok();\n    std::process::Command::new(\"x\");\n}\n"`;
   - `src/b.rs` = `"use std::{\n    collections::BTreeMap,\n    env,\n    path::Path,\n    time::SystemTime,\n};\nuse std::time::{Duration, Instant};\n"`;
   - `src/c.rs` = `"fn f(x: &mut std :: net :: TcpStream) {\n    let now = ::std::time::SystemTime::now();\n    println!(\"{now:?}\");\n    eprint!(\"x\");\n    dbg!(x);\n    std::thread::sleep(std::time::Duration::ZERO);\n}\n"`;
   - `src/d.rs` = `"use std::os::unix::fs::PermissionsExt;\n"`.
   It equals exactly, in this order: `impure` of `src/a.rs` with `std::fs`, `std::io`, `std::process`; `src/b.rs` with `std::env`, `std::time::Instant`, `std::time::SystemTime`; `src/c.rs` with `std::net`, `std::thread`, `std::time::SystemTime`, `dbg!`, `eprint!`, `println!`; `src/d.rs` with `std::os` (13 messages). Fails at the base: no message.
4. `pure_sources_and_comments_pass` (control). `core_purity_violations` of `src/e.rs` = `"//! Reads std::fs through a port.\nuse std::fmt::Write;\nuse std::iter;\nuse std::ops::Range;\nuse std::path::{Path, PathBuf};\nuse std::time::Duration;\n\n/// Never calls println! or std::env::var.\nfn f(s: &mut String, evidence: &dyn Fn(&Path) -> bool) -> Option<Duration> {\n    writeln!(s, \"x\").ok(); // dbg!(s)\n    let _ = evidence(Path::new(\"a\")); // std::process\n    my_println!();\n    None\n}\n\nfn g(f: &mut std::fmt::Formatter<'_>, process: u8) -> std::fmt::Result {\n    write!(f, \"{}\", process)\n}\n"` is empty.
5. `the_core_layer_sources_are_pure` (control). The crates of the blueprint's layer `core` are not empty; `sources` of them holds more than one file; `core_purity_violations` of them is empty, and the failure message lists what it found.
6. `tests_in_src_are_refused`. `unit_test_violations` of `crates/x/src/lib.rs` = `"pub fn f() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n"`, `crates/x/src/b.rs` = `"# [ test ]\nfn t() {}\n"` and `crates/x/src/c.rs` = `"// #[test]\n/// #[cfg(test)]\n#[cfg(feature = \"x\")]\nfn f() {}\n"` equals exactly `[in_src("crates/x/src/lib.rs", "#[cfg(test)]"), in_src("crates/x/src/lib.rs", "#[test]"), in_src("crates/x/src/b.rs", "#[test]")]`. Fails at the base: no message.
7. `no_product_crate_has_tests_in_src` (control). `sources` of the crates of every layer but `tooling` holds more than 10 files, and `unit_test_violations` of them is empty, and the failure message lists what it found.

### Locked cases changed in place

None. The RED removes two definitions from the locked file `crates/orq-arch/tests/blueprint.rs`, `Layer` (11-16) and `violations` (107-176), and adds one `use` line (choice 2). The 8 locked cases' bodies and the helpers they call do not change.

### Locked cases the change could affect

None is expected to fail (facts 2 and 5):
- `crates/orq-arch/tests/blueprint.rs`' 8 cases: the 7 fixture cases use `fixture()`, whose two layers have one crate each, so no dependency stays inside a layer; their texts do not change; `every_crate_follows_the_blueprint` passes with the stricter judge (fact 2);
- `crates/orq-arch/tests/clippy_bans.rs`: no change to `clippy.toml` or the workspace lints;
- `crates/orq-adapter-item-files/tests/item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line;
- every other crate: no product code, manifest or lockfile changes.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- inside a layer: 1 (the adapter case, beside an allowed core dependency, an external crate and an entry that uses everything) and 2 (the core's own crate refused, a layer that lists itself allowed);
- the core purity scan: 3 (each form: a path, a group over lines, a path inside a `std::{…}` group (`time::SystemTime`), a group under `std::time`, spaced `::`, a leading `::`, `&mut std::`, macros; one message per name; `std::os::unix::fs` is not `std::fs`) and 4 (allowed modules, `iter` beside `io`, `ops` beside `os`, comments, `writeln!`, `my_println!`, and a function body after `-> std::fmt::Result` that is not a group), with 5 on the real core;
- tests in `src/`: 6 (both markers, a spaced attribute, comments and another `cfg`), with 7 on the real crates.

## Expected size

7 new test cases (criteria 1 to 7) and no locked case changed: 7, under the caps of 24 and 40. At RED, 4 fail (1, 2, 3 and 6) and 3 pass (the controls 4, 5 and 7). Each criterion is one case, and none may split.

Product lines (non-test code), as measured in fact 6: `crates/orq-arch/src/lib.rs` about 88 added at the RED (80 of them moved from the test file, the rest stubs and imports) and about 147 added and 7 removed at the GREEN in the prototype, plus about 15 for the revised group rule (fact 5), so about 160; docs about 5 lines (`architecture/blueprint.toml` 1 changed, `docs/architecture.md` 1 changed and 3 added). About 255 product lines added, about 367 at 1.44x, far under the 1,000-line split rule. Tests: about 265 lines (65 in `blueprint.rs`, about 197 in `sources.rs`) and 78 moved out of `blueprint.rs`, for information only.
