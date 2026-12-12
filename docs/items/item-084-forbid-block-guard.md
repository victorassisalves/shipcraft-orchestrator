# Item 084: orq-arch checks that every crate root of the blueprint holds item 075's panic block

Lane: behavior
Area: arch

A new behavior of the architecture tests, not a fix of shipped behavior. Item 075 put one `#![forbid(...)]` block of six clippy lints (`unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`, `unimplemented`) at the root of each of the 10 crates (`crates/orq-core/src/lib.rs:6-14`, `crates/orq-cli/src/main.rs:18-26`, and the same 9 lines in the eight other roots, at cc7d87c). Nothing checks that the block stays, or that a new crate gets it. Item 075 left this as its open decision (a) and its Limits L3 ("a new product crate gets no block unless its PR adds it", `docs/items/item-075-panic-lints.md:23` and 194). Items 077 (the support layer) and 080 (the `app` layer) each add a crate, so the guard must land before them. This item adds a judge to `orq-arch` that reads a crate root's leading inner attributes and refuses a root without the block, and a real-workspace case that finds every crate root from the blueprint and `cargo metadata`, not from a list. The workspace complies today (Measured, fact 2), so no product crate changes; the judge is proven on fixtures, and the real workspace runs as a control.

Status: draft by Claude for the RED. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items (ADR-011, ADR-012): it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is behavior, with a RED and a GREEN. This item changes what `orq-arch`, the CI gate of ADR-004, refuses: a root without the block passes today and fails after. The two fixture cases fail against the stub (criteria 1 and 2). The real-workspace case passes before and after, because the workspace complies (fact 2), and a mutation shows it fails when a root loses the block (fact 3). In the mechanical lane the judge would be written beside tests that never failed, which proves nothing about whether it refuses anything.
- choice 2: the judge is a pure function in `crates/orq-arch/src/lib.rs`, `panic_block_violations`, beside item 074's `core_purity_violations` and `unit_test_violations` (`crates/orq-arch/src/lib.rs:115` and 151), taking `(path, text)` pairs and returning one message per root without the block. The test reads the files, as item 074's tests do (`crates/orq-arch/tests/sources.rs:37-67`). `orq-arch`'s dependencies do not change: `toml` and `serde_json` stay dev-dependencies.
- choice 3: which crates. Every crate of every layer of `architecture/blueprint.toml`, `tooling` included. Item 075's 10 roots are exactly the crates of the four layers today, `orq-arch` among them (075 choice 6, `docs/items/item-075-panic-lints.md:14`), so the derived set equals 075's list, and a crate that item 077 or 080 adds to any layer is covered with no change to `orq-arch`. The test does not copy the `!= "tooling"` filter of `no_product_crate_has_tests_in_src` (`crates/orq-arch/tests/sources.rs:189-195`). Open decision (b).
- choice 4: which files are roots. The `src_path` of every target of those crates whose kinds are not only `test`, `bench`, `example` or `custom-build`, from `cargo metadata --no-deps --format-version 1`, run as `workspace_crates` runs it (`crates/orq-arch/tests/blueprint.rs:86-99`). Today that is 10 roots: nine `src/lib.rs` (kind `lib`) and `crates/orq-cli/src/main.rs` (kind `bin`, `crates/orq-cli/Cargo.toml:9-11`). A file convention (`src/lib.rs` and `src/main.rs`) would silently miss a `[[bin]] path` elsewhere, `src/bin/*.rs` or a `[lib] path`; cargo's own target list does not. `crates/orq-cli/build.rs` is kind `custom-build` and stays out, as item 075 choice 7 left it out (`docs/items/item-075-panic-lints.md:15`). The case also fails when a crate of the blueprint yields no root, so a crate missing from the metadata or a typo in the blueprint cannot pass by finding nothing. A workspace crate that the blueprint does not list is skipped here, but the locked `every_crate_follows_the_blueprint` already refuses a crate in no layer (`crates/orq-arch/tests/blueprint.rs:101-110`), so it cannot escape the guard. Each root's path is cargo's `src_path` with the metadata's own `workspace_root` and the separator after it removed, `\` read as `/`, so the path does not depend on how the repository root was canonicalized.
- choice 5: where the block must be. Among the root's leading inner attributes: the `#![...]` attributes at the start of the file, with only whitespace and `//` comments (`//!` included) before and between them, read up to the first other text. This is where a crate-level attribute takes effect, and it is what makes the guard honest: a block inside a `mod` (it would cover that module only), after a `use`, in a comment, or inside a string literal is not the crate's block. It also keeps `orq-arch` from passing on its own source, which names the six lints as data. Other leading attributes are allowed before or after it, so `orq-cli`'s item 063 block stays first (`crates/orq-cli/src/main.rs:12-17`, pinned by `crates/orq-cli/tests/closed_streams.rs:309-327`).
- choice 6: "exactly". An attribute matches when its code text (item 074's `code_text`, `crates/orq-arch/src/lib.rs:179`: whitespace and `//` comments dropped, a single space kept between two word characters) equals the code text of item 075's block. So a block reflowed on one line or with other indentation matches; a block with a lint missing, an extra lint, the lints in another order, another reason, or another level does not. The fix is always the same: copy the block. Open decision (c).
- choice 7: the documented equivalent. Item 075 choice 5 says a crate that needs an exception changes its block to `deny` and adds `#[allow(clippy::<lint>, reason = "...")]` on the smallest item (`docs/items/item-075-panic-lints.md:13`). So the judge accepts the same block with `deny` in place of `forbid`, and nothing else: `warn` and `allow` are refused. The `#[allow]` itself is not checked (Limits, L3). Open decision (a).
- choice 8: one message per root, with its fix (ADR-004: "Lint messages state the fix", `docs/adr/adr-004.md:18`). The fix names `crates/orq-core/src/lib.rs` as the block's source, a file every checkout has.
- choice 9: the three cases go into a new file, `crates/orq-arch/tests/crate_roots.rs`, with its own small helpers (Frozen interface). No locked file changes: `blueprint.rs` and `sources.rs` keep their bodies and helpers. The block's text is written out in the test as a constant, so the locked cases pin it and a later change of the block needs a RED (Limits, L4).
- choice 10: no decision record. The rule exists: item 075 wrote it in `docs/architecture.md:38` (the rule "Product code does not unwrap, expect or panic") under spec-06 point 1. This item only checks it, so neither the blueprint nor an ADR changes. `architecture/blueprint.toml` is not edited.
- choice 11: the Area line is `arch`, as item 074's (`docs/items/item-074-arch-guardrails.md:3`). This item touches `crates/orq-arch` and two docs only.
- choice 12: the order. Item 075 has merged (4c0eec3), so the block exists at every root. This item runs before items 077 and 080, which add crates: from then on, their crates fail the real-workspace case until their roots hold the block, so each of them adds it in its own PR. Item 077's draft must not carry this guard (it moves here). Item 077's current draft still carries it (its choice 8, criteria 16 and 17, `PANIC_BLOCK` and its own `panic_block_violations`, with other rules: raw text held exactly once, no `deny` form, roots read from the `crates/*` folders); with this item kept, 077 takes the first branch of its own open decision (d): those leave 077, its stub crate's root holds item 075's block (its choice 9), and this item's criterion 3 covers that crate through the blueprint. That change is 077's drafter's, not this file's. Files shared with other drafts: `docs/architecture.md` is also edited by item 077 (its docs bullet, which as drafted appends an "(item 077)" clause to the same rule this item rewrites; that clause goes with 077's decision (d)) and by item 083 (one rule inserted right after that rule), and item 091 adds a rule under `## Rules`. Item 083's `Area: *` and item 077's `arch` make the queue run each of them apart from this item, but whichever lands second may need a rebase on adjacent lines; the GREEN finds the rule by its text, not its line number (Behavior, "Docs"). Item 083 also changes `crates/orq-core/src/lib.rs`, the root this item's message names as the block's source: the RED checks that it still holds the block (Process).
- choice 13: not a fix of shipped behavior. There is no `Fixes release:` line, and `shipcraft red` runs without `--fix`.

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) the `deny` form (choice 7). Accepting it follows item 075's exception policy; refusing it would make an exception change this guard's locked cases too. The cost: a root with the `deny` block and, after it, a crate-wide `#![allow(clippy::unwrap_used)]` passes both this guard and clippy (Limits, L3).
- (b) `tooling` (choice 3). A later tooling crate (a test kit, L5 of item 074) must hold the block too. Leaving `tooling` out would need a layer name in the test, as item 074 did for `no_product_crate_has_tests_in_src`.
- (c) the order and set of lints is exact (choice 6). A stricter block, with `indexing_slicing` for item 075's open decision (b), is refused until the item that adds the lint changes this guard.
- (d) `clippy::allow_attributes_without_reason` and a check of `#[allow]` reasons under the `deny` form (Limits, L3) are left out.

The file is `docs/items/item-084-forbid-block-guard.md`, so the branch is `item/084-forbid-block-guard`. Run it with plain `orq run`, or a queue entry without `--draft`, from main at cc7d87c or later, before items 077 and 080 (choice 12).

Sources:
- AGENTS.md (the Shipcraft block: the lanes, about 40 new cases, locked tests, the RED and GREEN sessions; format and lint), `.shipcraft/briefs/red.md` (two cases per rule; controls are fine), `.shipcraft.toml:7` (`test_globs`).
- Item 075 (`docs/items/item-075-panic-lints.md`: the block, Change step 1, lines 107-123; choices 5, 6 and 7, lines 13-15; open decision (a), line 23; L3, line 194), item 074 (`docs/items/item-074-arch-guardrails.md`: the judges' form and the real-workspace controls), item 063 (`crates/orq-cli/tests/closed_streams.rs:309-327`, the precedent for pinning a block), ADR-004 (`docs/adr/adr-004.md:18`).
- Code read at fd37197 and rechecked at cc7d87c (main today; between the two only `crates/orq-cli/src/main.rs`'s module comment and docs changed, which moved item 063's block to lines 12-17, item 075's to 18-26, ADR-004's sentence to line 18 and the architecture rule to line 38; no `orq-arch` code, blueprint or other root changed):
  - `architecture/blueprint.toml:9-28` (four layers, 10 crates);
  - `crates/orq-arch/src/lib.rs` (the module comment 1-5, the block 6-14, `unit_test_violations` 151, `code_text` 179), `crates/orq-arch/tests/blueprint.rs:12-17` and 86-99 (`repo_root`, `workspace_crates`), `crates/orq-arch/tests/sources.rs:17-35` and 189-208;
  - the first 26 lines of each `crates/*/src/lib.rs` and of `crates/orq-cli/src/main.rs`; `crates/orq-cli/Cargo.toml:9-11`; `docs/architecture.md:3` and 38.

## Discovery card

- Problem:
  - Item 075's block (`crates/orq-core/src/lib.rs:6-14`) is held by nothing. A root that loses it, or a new crate that never gets it, still builds, and clippy then lets `unwrap`, `expect` and `panic!` through in that crate, which spec-06 point 1 ("orq never exits 101") rules out.
  - Items 077 and 080 add crates. Item 075 recommended folding the guard into item 077 (`docs/items/item-075-panic-lints.md:23`); it is its own item so that it lands first and both new crates meet it.
- Success signal, on fixtures and on the real workspace:
  - a root without the block, or with it changed, commented out, in a string, inside a `mod` or after an item, gets exactly one message with its fix (criterion 1);
  - the block passes after a module comment, after item 063's block, as the first line, reflowed on one line, and in its `deny` form, while a block with its lints reordered gets one message (criterion 2);
  - the 10 real roots, found from the blueprint and `cargo metadata`, pass; removing the block from any one of them, or adding a crate to the blueprint whose root lacks it, fails CI with the message (criterion 3, fact 3).
- Out of this item:
  - the `#[allow]` reasons under a `deny` block, and `allow_attributes_without_reason` (open decision (d));
  - `build.rs`, tests, benches and examples (choice 4);
  - a change of the block itself (open decision (c)).
- Process:
  - Before the RED, the orchestrating session commits this file on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - The RED starts from main at cc7d87c or later. It re-reads `crates/orq-arch/src/lib.rs` and the 10 roots; if a root no longer holds the block, it stops and reports. It checks in particular that `crates/orq-core/src/lib.rs`, which the message names as the block's source, still holds it unchanged (item 083 also edits that file).
  - The RED adds the stub `panic_block_violations`, returning `Vec::new()`, with parameter `_roots` (AGENTS.md: a stub's unused argument takes a leading `_`), at the end of `crates/orq-arch/src/lib.rs`, and writes `crates/orq-arch/tests/crate_roots.rs` with criteria 1 to 3. It changes no other file.
  - At RED, criteria 1 and 2 fail; criterion 3 is a control and passes with the stub. The 17 locked cases of `orq-arch` pass (10 in `blueprint.rs`, 1 in `clippy_bans.rs`, 6 in `sources.rs`). If the control fails, another criterion passes, or a locked case fails, the RED stops and reports before `shipcraft red`.
  - The RED runs `cargo fmt` and `cargo clippy --workspace --all-targets --locked -- -D warnings`, then `shipcraft red` (no `--fix`, choice 13), and commits the test file, the stub and the lock in one commit, `test: RED for item 084`.
  - The GREEN writes the judge (Behavior), edits the docs (Behavior, "Docs"), runs `cargo fmt` and clippy, and makes one commit. Its code sits under item 075's block, so it uses no `unwrap`, `expect` or `panic!`.

## Measured for this item

Measured at fd37197 in a scratch clone with its own target folder, deleted afterwards, with the pinned toolchain (`rust-toolchain.toml`: 1.99.1).

1. The targets. `cargo metadata --no-deps` lists, for the 10 crates of the blueprint, one `lib` target each for the nine library crates (`crates/<name>/src/lib.rs`), one `bin` target for `orq-cli` (`crates/orq-cli/src/main.rs`), one `custom-build` target (`crates/orq-cli/build.rs`), and `test` targets only otherwise. No crate has a `bench`, `example`, `proc-macro` or `src/bin` target.
2. The roots today. Each of the 10 roots holds item 075's block, byte for byte, among its leading inner attributes: right after the module comment in eight of them, as the first lines of `crates/orq-adapter-agent/src/lib.rs` (1-9, no module comment), and after item 063's block in `crates/orq-cli/src/main.rs` (9-17 at fd37197; 18-26 at cc7d87c, after a longer module comment, read again for this revision). No root holds a `deny` form.
3. A prototype: the stub, the three cases of criteria 1 to 3, then the judge of Behavior.
   - RED state (`cargo test -p orq-arch --test crate_roots`): criteria 1 and 2 fail (the stub returns no message), and criterion 3 passes. The other 17 `orq-arch` cases were not run at the RED state; the stub changes none of their code, and the RED confirms they pass (Process).
   - GREEN state: all 20 `orq-arch` cases pass (`cargo test -p orq-arch --locked`); `cargo fmt` and `cargo clippy -p orq-arch --all-targets --locked -- -D warnings` are clean under item 075's block.
   - Mutations, one at a time, undone after: the block removed from `crates/orq-adapter-notify/src/lib.rs`, from `crates/orq-arch/src/lib.rs` (whose source also names the six lints as data) and from `crates/orq-cli/src/main.rs` (item 063's block left in place): criterion 3 fails with exactly one message, for that root. A new crate `orq-support` (`src/lib.rs` without the block) in a new `[layers.support]` of the blueprint: criterion 3 fails with one message for `crates/orq-support/src/lib.rs`, with no change to `orq-arch`.
4. Sizes after `cargo fmt`: `crates/orq-arch/src/lib.rs` +94 (`git diff --numstat`, the stub included). `crates/orq-arch/tests/crate_roots.rs` 187 lines (`wc -l`).

## Behavior

### `panic_block_violations` (`crates/orq-arch/src/lib.rs`)

Input: `(path, text)` pairs, one per crate root. Output: for each pair in input order, at most one message, the text of the Frozen interface, when none of the root's leading inner attributes matches.

- The leading inner attributes: from the start of `text`, repeatedly skip whitespace; a line starting with `//` (any `//`, `//!` and `///` included) is skipped to its end; an attribute starting with `#![` is read through its matching `]` (brackets counted, string literals with their `\` escapes skipped) and kept; anything else ends the list. An attribute that never closes ends the list.
- An attribute matches when its code text (the `code_text` of item 074) equals the code text of item 075's block, or of the same block with `deny` in place of `forbid`. Item 075's block, as its Change step 1 wrote it:

  ```rust
  #![forbid(
      clippy::unwrap_used,
      clippy::expect_used,
      clippy::panic,
      clippy::unreachable,
      clippy::todo,
      clippy::unimplemented,
      reason = "product code returns an error and never panics; tests may (item 075)"
  )]
  ```

- The library does not hold that block as one piece of text: it builds the wanted text from the six lint names and the reason, so its own source passes only through its real attribute (fact 3).

### Docs (in the GREEN commit)

- `crates/orq-arch/src/lib.rs`'s module comment: after "or a test in a product crate's `src/`" add ", or a crate root without item 075's panic block (item 084)".
- `docs/architecture.md`, the rule that starts "Product code does not unwrap, expect or panic" (line 38 at cc7d87c; the GREEN finds it by that text, not by its line number, since items 077 and 083 edit next to it, choice 12): "each product crate's root forbids" becomes "each crate root of the blueprint (the product crates and `orq-arch`) forbids", and "and GitHub's lint job runs clippy (item 075, spec-06 point 1)" becomes "GitHub's lint job runs clippy, and `orq-arch` checks that every crate root holds the block (items 075 and 084, spec-06 point 1)". If the rule already carries another clause on this guard (item 077's draft adds "(item 077)" there), the GREEN stops and reports instead of merging the two.

Nothing else changes: no `Cargo.toml`, `Cargo.lock`, `clippy.toml`, blueprint, ADR, product crate root or locked test.

## Limits and open points for later items (not tested here)

- L1: a `/* */` comment before the block ends the leading attributes, so a root that has one is refused though the compiler would accept it. No root has one; the fix is a `//` comment.
- L2: `#![cfg_attr(..., forbid(...))]` is not the block, and is refused. A crate whose root is generated or included (`include!`) is not read through.
- L3: under the `deny` form, the judge does not check that each `#[allow(clippy::<lint>)]` has a `reason` or sits on the smallest item (item 075 choice 5), and it does not refuse a crate-wide inner `#![allow(clippy::<lint>)]` among the leading attributes, which lifts a `deny` for the whole crate. Review keeps that; refusing an inner `allow` of the six lints is a new rule for a later item (open decisions (a) and (d)).
- L4: the locked cases write the block out. A later item that changes the block (for example item 075's open decision (b)) changes this guard's cases through its own RED.
- L5: clippy is still what refuses an `unwrap`; this guard only keeps the clippy setting in place. Clippy runs in GitHub's `lint` job (`.github/workflows/ci.yml:29`), and this guard runs wherever the suite runs.
- L6: `crate_roots.rs` reads the blueprint and `cargo metadata` with its own code (about 60 lines), as `sources.rs` reads the blueprint with its own (item 074, L5). A shared test kit is left to a later item.
- L7: a root that holds the block twice among its leading attributes passes. It is harmless: rustc and clippy accept a repeated lint attribute, and the guard only asks that the block be there. Item 077's draft refused a duplicate; this item does not.
- L8: the attribute reader skips `"..."` string literals with their `\` escapes, but not raw strings (`r#"..."#`) or a `//` comment inside a multi-line attribute. A `]` in either ends that attribute early, so its code text no longer matches and the root is refused: a false refusal, never a false pass. No root has one.
- L9: some refusals are not tested by a case of their own: an extra lint in the block (choice 6), `allow` in place of `forbid` (choice 7; `warn` is tested) and an attribute that never closes (Behavior). Equality on `code_text` refuses the first two by the same path as cases c and e of criterion 1, and an unclosed attribute ends the list with no match.

## Frozen interface

New in `crates/orq-arch/src/lib.rs`, at `orq_arch`'s top level:

```rust
/// Item 084: `(path, text)` of each crate root (the `src_path` of each lib or bin target); one
/// message per root whose leading inner attributes do not include item 075's panic block.
pub fn panic_block_violations(roots: &[(&str, &str)]) -> Vec<String>;
```

The text, with `{path}` filled in: `` `{path}` is a crate root without item 075's panic block: its leading inner attributes do not include it. Fix: copy the `#![forbid(clippy::unwrap_used, …)]` block of crates/orq-core/src/lib.rs, unchanged, after the module comment and before the first item (`deny` in place of `forbid` only for an exception, item 075 choice 5). `` (the `…` is the character U+2026). The same text as the Rust expression the GREEN returns for each refused root, with no space before the first backtick or after the final period:

```rust
format!("`{path}` is a crate root without item 075's panic block: its leading inner attributes do not include it. Fix: copy the `#![forbid(clippy::unwrap_used, …)]` block of crates/orq-core/src/lib.rs, unchanged, after the module comment and before the first item (`deny` in place of `forbid` only for an exception, item 075 choice 5).")
```

The test file's helpers (`crates/orq-arch/tests/crate_roots.rs`), written by the RED:
- `BLOCK`: item 075's block as in Behavior, each line ending in `\n`; `PRINT_BLOCK`: item 063's block (`crates/orq-cli/src/main.rs:12-17`), each line ending in `\n`.
- `repo_root()` as in `blueprint.rs` (12-17); `blueprint_crates(root)`: the names in the `crates` list of every layer of `architecture/blueprint.toml`; `crate_roots(root, crates)`: `(crate, path from the repository root with / separators)` of every target of those crates whose kinds are not all among `test`, `bench`, `example` and `custom-build`, from `cargo metadata --no-deps --format-version 1` run with `$CARGO` (or `cargo`) in the repository root, the path being the target's `src_path` with the metadata's `workspace_root` removed (choice 4), sorted; `missing(path)`: the text above.

## Acceptance criteria (countable)

Each criterion is one `#[test]` function with the name given, in `crates/orq-arch/tests/crate_roots.rs`. "Fails at the base" means with the stub of Process.

1. `crate_roots_without_the_panic_block_are_refused`. `panic_block_violations` of nine roots equals exactly, in this order, `missing` of each of their paths:
   - `crates/a/src/lib.rs` = `"//! A.\n\npub fn f() {}\n"`;
   - `crates/b/src/main.rs` = `"//! B.\n"`, then `PRINT_BLOCK`, then `"\nfn main() {}\n"`;
   - `crates/c/src/lib.rs` = `BLOCK` without its line `    clippy::todo,\n`;
   - `crates/d/src/lib.rs` = each line of `BLOCK` with `// ` before it;
   - `crates/e/src/lib.rs` = `BLOCK` with `#![warn(` for `#![forbid(`;
   - `crates/f/src/lib.rs` = `BLOCK` with `(item 999)` for `(item 075)`;
   - `crates/g/src/lib.rs` = `const BLOCK: &str = ` and `BLOCK` as a Rust string literal (`{:?}`), then `;\n`;
   - `crates/h/src/lib.rs` = `"mod inner {\n"`, `BLOCK`, `"}\n"`;
   - `crates/i/src/lib.rs` = `"use std::fmt;\n"`, then `BLOCK`.
   Fails at the base: no message.
2. `the_panic_block_passes_in_its_forms`. `panic_block_violations` of six roots equals exactly `[missing("crates/order/src/lib.rs")]`:
   - `crates/core/src/lib.rs` = `"//! Core.\n//!\n//! More.\n"`, `BLOCK`, `"\n#[derive(Debug)]\npub enum Lane {}\n"`;
   - `crates/cli/src/main.rs` = `"//! Orq.\n"`, `PRINT_BLOCK`, `BLOCK`, `"\nuse std::fmt;\n"`;
   - `crates/agent/src/lib.rs` = `BLOCK`, `"\nuse orq_core::Refusal;\n"`;
   - `crates/one/src/lib.rs` = `"//! One.\n#![forbid(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unreachable, clippy::todo, clippy::unimplemented, reason = \"product code returns an error and never panics; tests may (item 075)\")]\npub fn f() {}\n"`;
   - `crates/deny/src/lib.rs` = `"//! Exception.\n"`, then `BLOCK` with `#![deny(` for `#![forbid(`;
   - `crates/order/src/lib.rs` = `BLOCK` with its `unwrap_used` and `expect_used` lines swapped.
   Fails at the base: no message.
3. `every_crate_root_holds_the_panic_block` (control). With `crates = blueprint_crates(repo_root())` and `roots = crate_roots(root, &crates)`: every crate of `crates` has at least one root (the failure names the crate); there are at least 10 roots; they include `crates/orq-core/src/lib.rs` and `crates/orq-cli/src/main.rs` and no path ending in `build.rs`; and `panic_block_violations` of each root's path and text is empty, the failure message listing what it found.

### Locked cases changed in place

None. The RED adds a stub to `crates/orq-arch/src/lib.rs` (not a test file) and one new test file.

### Locked cases the change could affect

None is expected to fail (facts 2 and 3):
- `crates/orq-arch/tests/blueprint.rs` (10 cases), `clippy_bans.rs` (1) and `sources.rs` (6): no blueprint, manifest, `clippy.toml` or core source changes; `orq-arch` is in `tooling`, which `no_product_crate_has_tests_in_src` does not read, and the judge holds no test marker;
- `crates/orq-cli/tests/closed_streams.rs:309-327`: `main.rs` does not change;
- `crates/orq-adapter-item-files/tests/item_card.rs`, `item_areas.rs` and `item_shipped_fix.rs`: this file loads, its `Area:` is valid, its card is complete, and it has no `Fixes release:` line.

Which case covers which rule's boundary (red.md's "two cases per rule"):
- a root without the block is refused: 1 (no block, only another block, a lint missing, commented out, `warn`, another reason, in a string, in a `mod`, after an item);
- the block passes in its forms and only those: 2 (after a module comment, after item 063's block, first in the file, on one line, `deny`, and lints reordered refused), with 3 on the real roots found from the blueprint and cargo.

## Expected size

3 new test cases (criteria 1 to 3) and no locked case changed: 3, under the caps of 24 and 40. At RED, 2 fail (1 and 2) and 1 passes (the control 3).

Product lines (non-test code), as measured in fact 4: `crates/orq-arch/src/lib.rs` about 94 added at the GREEN (6 of them the RED's stub); docs 2 lines changed (`crates/orq-arch/src/lib.rs`'s module comment and the rule of `docs/architecture.md`). About 96 product lines, about 138 at 1.44x, far under the 1,000-line split rule. Tests: about 187 lines in `crates/orq-arch/tests/crate_roots.rs`, for information only.
