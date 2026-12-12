# Item 075: product code may not unwrap, expect or panic: clippy forbids it in every product crate, and the core's four uses go

Lane: mechanical
Area: *

A mechanical change from the architecture plan's G2 ("deny unwrap/expect/panic outside tests"), in support of spec-06 point 1, "orq never exits 101" (`docs/specs/spec-06-environment-contract.md:28`). Today nothing keeps a panic out of product code: the workspace's clippy table only warns on `clippy::all` (`Cargo.toml:13-16`), and `unwrap_used`, `expect_used`, `panic` and `unreachable` are restriction lints that `all` does not hold. Product code has exactly four of them, all in `orq-core`, and all four are provably never reached (Measured, facts 2 and 3). This item rewrites those four so that the compiler or a guard proves what the panic only asserted, with the same values, the same order of calls and the same texts. It then puts one `#![forbid(...)]` block of six lints at the root of every product crate. No observable behavior changes, so there is no RED, no lock and no new test. GitHub's `lint` job enforces the lints, as it enforces item 063's block (`.github/workflows/ci.yml:28-29`).

Status: draft by Claude. On 2026-12-11 Victor gave the orchestrating session full autonomy over the architecture items: it decides each open point with the recommended default and lists it. So the orchestrating session takes the choices below as the owner's, and the PR lists them:
- choice 1: the lane is mechanical. AGENTS.md puts a change on the mechanical lane when it "changes no behavior". Each of the four sites is unreachable, and each rewrite keeps every reachable path as it is (Choices, 1). The three locked case groups that reach the rewritten code pass unchanged, and a mutation of three of the four rewrites makes them fail (fact 5). The lints themselves are compile-time settings: a test that pins them would fail before the change and so belong to a behavior item (open decision (a)). If the session finds a use that is not listed in fact 2, or a rewrite that would change an exit code, a message or an order of calls, it undoes every edit and stops, as the mechanical prompt says (`crates/orq-core/src/pr/item.rs:40-42`).
- choice 2: the lints are `clippy::unwrap_used`, `clippy::expect_used`, `clippy::panic`, `clippy::unreachable`, `clippy::todo` and `clippy::unimplemented`. The last three each panic as `panic!` does, and `clippy::panic` does not cover them. `unreachable` has two uses (fact 2); `todo` and `unimplemented` have none, so they cost nothing.
- choice 3: `clippy::indexing_slicing` and `clippy::string_slice` stay out of this item. They have 96 uses in product code (88 and 8, fact 4), against 4 for the six lints of choice 2, and each rewrite into `get` adds an error path that a reader must prove dead. Every one that was read is bounded in its own function, and none was found reachable (fact 4). Open decision (b).
- choice 4: the lints are set at each product crate's root, not in the workspace's `[workspace.lints.clippy]` (`Cargo.toml:13-16`). A workspace lint applies to every target of every crate, integration tests included. With the six lints set there, and with `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` set in `clippy.toml`, clippy reports 2,281 uses in 210 files under `crates/*/tests` (fact 1). Those settings exempt only `#[test]` functions and `#[cfg(test)]` modules, not a test file's helpers and fixtures, and most of those files are locked. A crate-root attribute in `src/lib.rs` or `src/main.rs` covers that target only. `orq-cli` already holds its print ban that way (`crates/orq-cli/src/main.rs:3-8`, item 063). So `Cargo.toml` and `clippy.toml` do not change, and neither does `crates/orq-arch/tests/clippy_bans.rs`, which reads them (item 057). Item 057's choice 4 says lint levels stay in `[workspace.lints]` except item 063's crate attribute (`docs/items/item-057-argv-utf8.md:88`, amended by item 063, `docs/items/item-063-stderr-closed-pipe.md:156`); this item amends that sentence the same way (Change, step 7).
- choice 5: `forbid`, not `deny`. No product code needs an exception after this item (fact 2), and `forbid` keeps it so: no `#[allow]` inside the crate can lift it. `forbid` also matches item 063's block. The policy for a later exception: the PR that needs one changes that crate's block to `deny`, and the exception is `#[allow(clippy::<lint>, reason = "<why it cannot panic>")]` on the smallest item that needs it. The repository writes a lint's reason in the attribute (`crates/orq-cli/src/main.rs:7`), so this policy uses that form rather than a `// reason:` comment. `forbid` compiles with every derive and macro in use (fact 6).
- choice 6: the block covers the 10 product crate roots: the `src/lib.rs` of `orq-core`, of the seven adapters and of `orq-arch`, and `crates/orq-cli/src/main.rs`. `orq-arch` is in the `tooling` layer, but its `src/lib.rs` holds item 074's judges, which item 074 wrote without `unwrap`, `expect` or `panic!` so that "a later rule against them outside tests finds nothing there" (`docs/items/item-074-arch-guardrails.md:18`, choice 11). No product crate has unit tests in `src/` (item 074 checks it), so the block needs no `cfg_attr(not(test), …)`.
- choice 7: `crates/orq-cli/build.rs` is left out. It has one `expect` (`crates/orq-cli/build.rs:9`, reading `version.txt`). A build script runs on the machine that builds orq, never in the shipped binary, and a panic with a message is how a build script stops a build. spec-06's "orq never exits 101" is about the `orq` program. Open decision (c).
- choice 8: in `crates/orq-cli/src/main.rs` the new block goes right after item 063's block, as a second attribute. The locked `print_macros_are_forbidden_in_the_binary` (`crates/orq-cli/tests/closed_streams.rs:309-327`) asserts that the first six lines after the module comment are exactly item 063's block and that the block appears once. Merging the six lints into it would break that case.
- choice 9: each site gets the smallest rewrite that removes the panic, with no new error path (Choices, 1). `take_item_lock_with` and `take_queue_lock` become `loop`s, which the compiler knows never end but by `return`, so their trailing `unreachable!` goes. The queue loop's `expect` becomes a third condition of the same `if`, a let chain (Rust 2024, `Cargo.toml:6`). `Notice::pending`'s `Sha::parse(…).expect(…)` of a constant becomes a private, infallible `Sha::forty_zeros` beside `Sha::parse`. Zero `#[allow]` remains.
- choice 10: the Area line is `*`, the whole project (`crates/orq-core/src/queue.rs:120-122`, pinned by the locked `missing_empty_and_star_values_hold_the_whole_project`, `crates/orq-adapter-item-files/tests/item_areas.rs:111-121`, whose cases include `"# T\nArea: *\n"`; spec-05 states the missing and empty forms, `docs/specs/spec-05-queue-and-limits.md:21-22`). The item touches the root of every product crate, so the queue must not run it beside any other item of this project, and no other item may start while it runs. It runs after items 073 and 074 merge (Process).
- choice 11: not a fix of shipped behavior. No reachable panic was found (facts 2 to 4), so there is no `Fixes release:` line and no escape record. The mechanical lane refuses that line anyway (`crates/orq-adapter-item-files/src/lib.rs:353-357`).
- choice 12: the docs. `docs/architecture.md` gains one rule (Change, step 5). spec-06 point 1's rule does not change; its `Enforced by:` line (`docs/specs/spec-06-environment-contract.md:36`) names this item beside items 057, 063 and 073, as item 063 did for itself ("no rule changes; only where it is enforced", `docs/items/item-063-stderr-closed-pipe.md:149-153`) (Change, step 6). No table row is added: that table lists escape fixes, and this item is none (choice 11). Item 057's choice 4 is amended (choice 4; Change, step 7).

Open decisions for Victor (the orchestrating session took them as above; each is raised in the PR and can be reversed by a later item):
- (a) a guard. Nothing checks that a product crate root holds the block. A crate that item 077 (the support layer) or item 080 (the `app` layer) creates must add it by hand. A later `arch` item could pin it, in the way `closed_streams.rs:309-327` pins item 063's block. That would be a new failing test, so a behavior item. Recommended: fold it into item 077, which creates the first new crate.
- (b) `indexing_slicing` and `string_slice` (choice 3), and the `assert!` family (Limits, L1): a later item of its own, with every one of the 96 sites read and each either rewritten or given a reason (fact 4).
- (c) `build.rs` (choice 7): it could return `Result` from `main` with the same text, at the cost of a different build-failure format.
- (d) `forbid` (choice 5): with `deny`, a later exception needs only the `#[allow(…, reason = …)]`, not a change of the crate's block.
- (e) `clippy::allow_attributes_without_reason` would make every `#[allow]` give a reason. The one bare `#[allow]` in product code (`crates/orq-core/src/queue.rs:654`, `too_many_arguments`) would need one. Left out to keep this item to the panic lints.

The file is `docs/items/item-075-panic-lints.md`, so the branch is `item/075-panic-lints`. Run it with plain `orq run`, or a queue entry without `--draft`, from main once items 073 and 074 have merged (Process).

Sources:
- AGENTS.md (the Shipcraft block: the lanes; format and lint, lines 29-30), `.github/workflows/ci.yml:26-29` (the `lint` job: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`).
- The architecture plan, G2 (deny `unwrap`, `expect` and `panic` outside tests; every crate; nothing else in flight). spec-06 point 1 (`docs/specs/spec-06-environment-contract.md:25-32`).
- Items 057 (the clippy ban of `std::env::args`, `clippy.toml:1-4`, `crates/orq-arch/tests/clippy_bans.rs`), 063 (the crate-root `forbid` block, `crates/orq-cli/src/main.rs:3-8`, pinned by `crates/orq-cli/tests/closed_streams.rs:309-327`), 074 (choice 11; tests stay out of `src/`), 014 (the form of a mechanical item), 010 (the mechanical session's prompt, `crates/orq-core/src/pr/item.rs:8-55`).
- Code read at d77adff (main after item 072):
  - `Cargo.toml:5-16` (edition 2024, the workspace lints), `clippy.toml:1-4`;
  - `crates/orq-core/src/lib.rs`: the module comment 1-5, `Sha` 101-127 (`parse` 110-126), `Notice::pending` 2593-2603 (the `expect` at 2599-2600);
  - `crates/orq-core/src/item_lock.rs`: `ITEM_LOCK_TRIES` 6, `take_item_lock_with` 124-215 (the `for` at 136-137, the `match` and its arms 139-211, the `unreachable!` at 214);
  - `crates/orq-core/src/queue_loop.rs`: `QUEUE_LOCK_TRIES` 18, `stopping` 360, `alive` 430-432, `stop` 434, `take_queue_lock` 1003-1072 (the `for` at 1007, `last` at 1014, the `unreachable!` at 1071), `queue_loop` 1076, the drain check 1136-1138;
  - `crates/orq-core/src/queue.rs:114-126` (`Areas::named`: `*` is the whole project) and 654;
  - `crates/orq-cli/src/main.rs:1-8`, `crates/orq-cli/build.rs:1-11`, the first lines of each `crates/*/src/lib.rs`;
  - `crates/orq-adapter-item-files/src/lib.rs:128-147` (`Lane:`) and 353-357.
- Items 073 and 074 read at the heads of their branches, both with GREEN and closed lock, not yet merged: 073 at 7fa0836, 074 at 1cd9216 after its PR review round (fact 7).

## Discovery card

- Problem:
  - Product code can panic, and nothing stops a new panic. `clippy::all` (`Cargo.toml:14`) holds none of the lints that refuse `unwrap`, `expect`, `panic!` or `unreachable!`, so a new `.unwrap()` in `orq-core` passes CI. A panic exits 101, which spec-06 point 1 rules out (`docs/specs/spec-06-environment-contract.md:28`).
  - The four uses that exist (fact 2) are unreachable, but only a reader knows it: two `unreachable!` after loops whose last pass always returns, one `expect` after an `is_some()` check, and one `expect` on a constant.
- Success signal:
  - `cargo clippy --workspace --all-targets --locked -- -D warnings` passes with the block in every product crate root, and fails on a `.unwrap()`, `.expect(…)`, `panic!`, `unreachable!`, `todo!` or `unimplemented!` added to any of them (criteria 1 to 3);
  - `grep` finds none of those six in `crates/*/src` (criterion 4);
  - every test passes unchanged, the locked cases that reach the four rewrites included (criteria 5 and 6).
- Out of this item:
  - indexing and string slicing (choice 3, open decision (b)); `build.rs` (choice 7);
  - a test that pins the block (open decision (a));
  - panics these lints do not see (Limits, L1).
- Process:
  - Before the run, the orchestrating session commits this file on main as docs, after `cargo test -p orq-adapter-item-files --locked` passes with it in `docs/items/`.
  - The run starts from main after items 073 and 074 merge. The session anchors each edit on the quoted text of Change, not on line numbers: item 073 adds lines above `Notice::pending` in `crates/orq-core/src/lib.rs` (its `expect` is at 2614 on 073's branch) and changes `crates/orq-cli/src/main.rs`, and item 074 rewrites `crates/orq-arch/src/lib.rs` (fact 7).
  - One mechanical session (`crates/orq-core/src/pr/item.rs:8-55`) makes Change's steps 1 to 7, runs `cargo fmt`, the clippy command of AGENTS.md and the tests of criterion 5 in one run, and makes one commit, `refactor: item 075, product crates forbid unwrap, expect and panic (clippy)`.

## Measured for this item

Measured at d77adff in a scratch copy with its own target folder, deleted afterwards, with the pinned toolchain (`rust-toolchain.toml`: 1.99.1).

1. Where the lints can be set. With the six lints of choice 2 plus `indexing_slicing`, `string_slice`, `unwrap_in_result` and `get_unwrap` set to `warn` in `[workspace.lints.clippy]`, and with `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests` and `allow-indexing-slicing-in-tests` set to `true` in `clippy.toml`, `cargo clippy --workspace --all-targets --locked` reported 2,674 distinct sites in `crates/*/tests`. 2,281 of them, in 210 files, belong to the six lints of choice 2: `orq-cli` 1,271, `orq-core` 403, `orq-adapter-journal` 195, `orq-adapter-item-files` 134, `orq-adapter-git` 96, `orq-adapter-agent` 60, `orq-adapter-shipcraft` 58, `orq-adapter-github` 35, `orq-adapter-notify` 15, `orq-arch` 14. An example is a helper outside any `#[test]` function: `crates/orq-cli/tests/pending.rs:776-784` (`check_schema`, `unwrap` and `panic!`).
2. Product code, `crates/*/src` (the same run, and `grep -rnE '\.unwrap\(\)|\.expect\(|panic!|unreachable!|todo!|unimplemented!' crates/*/src`, which finds the same four):
   - `crates/orq-core/src/lib.rs:2599-2600`: `Sha::parse("0000000000000000000000000000000000000000").expect("forty zeros are a sha")` in `Notice::pending`;
   - `crates/orq-core/src/item_lock.rs:214`: `unreachable!("the last try always returns")` after `for n in 1..=ITEM_LOCK_TRIES` (136);
   - `crates/orq-core/src/queue_loop.rs:1071`: `unreachable!("the last take returns")` after `for take in 1..=QUEUE_LOCK_TRIES` (1007);
   - `crates/orq-core/src/queue_loop.rs:1137`: `run.stopping.take().expect("stopping")` under `if run.stopping.is_some() && run.alive() == 0` (1136).
   - Per crate: `orq-core` 4 (2 `expect`, 2 `unreachable!`), every other crate 0. No `unwrap`, `panic!`, `todo!` or `unimplemented!` anywhere in `crates/*/src`. Outside `src/`, `crates/orq-cli/build.rs:9` has one `expect` (choice 7).
3. Why each is never reached:
   - `Sha::parse` returns `Some` for exactly 40 or 64 ASCII hex digits (`crates/orq-core/src/lib.rs:110-126`). The argument is a constant of 40 `0`s.
   - `take_item_lock_with`: with `final_try` true (137), every arm returns: `Taken` (140), a holder (`if final_try || …`, 145), no holder (`if final_try`, 167), a reader (`if final_try`, 181), an error (197-210). `ITEM_LOCK_TRIES` is 20 (6), so the last pass has `final_try` true.
   - `take_queue_lock`: with `last` true (1014), every arm returns: `Taken` (1016), a holder (`if previous == Some(pid) || last`, 1022), any other take (`if last`, 1042), an error (1058). The stop check above them returns too (1011). `QUEUE_LOCK_TRIES` is 20 (18).
   - The drain check: the `if` holds only when `run.stopping.is_some()`. `run.alive()` takes `&self` (430-432) and cannot change `stopping`, so `take()` returns `Some`.
4. Indexing and string slicing in `crates/*/src` (choice 3), from the run of fact 1: `indexing_slicing` 88 (`orq-core` 59, `orq-adapter-item-files` 16, `orq-cli` 9, `orq-adapter-shipcraft` 2, `orq-adapter-agent` 1, `orq-adapter-journal` 1) and `string_slice` 8 (`orq-core` 3, `orq-adapter-git` 2, `orq-adapter-item-files` 2, `orq-adapter-shipcraft` 1). All 8 `string_slice` sites were read, and each slices at a boundary that is safe in its own function. Five cut at a prefix or line start already matched or at an ASCII run: `crates/orq-adapter-git/src/lib.rs:281` and 785, `crates/orq-adapter-item-files/src/lib.rs:84` and 214, `crates/orq-adapter-shipcraft/src/lib.rs:160`. Two cut after a `while !is_char_boundary` loop: `crates/orq-core/src/draft.rs:139`, `crates/orq-core/src/fix.rs:158`. One cuts 12 of a commit id's at least 40 ASCII digits: `crates/orq-core/src/numbers.rs:59`. Of the 88 `indexing_slicing` sites, every one outside `crates/orq-core/src/pack.rs` and `queue_loop.rs` was read, and so were `pack.rs:35-123` (SHA-256 over fixed-size arrays) and the index loops of `queue_loop.rs:392-402` and 877-899 (`0..self.started.len()`). Each index comes from a length check, a `position`/`rposition` in the same slice, a fixed-size array, or a range over the slice's own length. None was found reachable. This is a reading, not a proof; open decision (b) makes it one.
5. The prototype: Change's steps 1 to 4 applied to d77adff in the scratch copy.
   - `cargo fmt --all --check` passes; `cargo clippy --workspace --all-targets --locked -- -D warnings` passes; `cargo build --workspace --locked` passes.
   - Before steps 2 to 4, the same clippy run fails on exactly the four sites of fact 2 (and only in `orq-core`, the first crate to fail).
   - `cargo test --workspace --locked` with `ORQ_SESSION` unset passes: 1,140 tests, 0 failed.
   - Mutations, one at a time, with `cargo test -p orq-core --locked` (each change undone after):
     - item lock `n >= ITEM_LOCK_TRIES` made `n > ITEM_LOCK_TRIES` (21 tries): `readers_and_unwritten_holders_retry_at_most_twenty_takes` (`crates/orq-core/tests/item_lock.rs:218`) and `refusals_after_several_tries_keep_their_texts` (`crates/orq-core/tests/item_lock_since.rs:178`) fail;
     - `Sha::forty_zeros` writing `1`s: `a_pending_notice_names_its_wait_and_no_pr` (`crates/orq-core/tests/pending_notice.rs:8`) fails;
     - the drain check without `run.alive() == 0`: `failed_spawn_and_watch_stop_later_starts_but_drain_other_children` (`crates/orq-core/tests/queue_loop.rs:543`), `signal_wins_over_failed_start_refusal` (`crates/orq-core/tests/queue_stop.rs:499`) and `failed_spawn_stops_before_wait_lines_and_drains_children` (`crates/orq-core/tests/queue_wait_lines.rs:753`) fail;
     - queue lock `take >= QUEUE_LOCK_TRIES` made `take > QUEUE_LOCK_TRIES`: no case of `orq-core`, and no `queue*` case of `orq-cli`, fails. The queue lock's number of tries is not pinned, so this rewrite rests on fact 3's reading: the `loop` keeps the `for`'s order (sleep before each take after the first, stop check, take), and `last` is true at take 20 as before.
6. `forbid` against `deny`: the prototype ran with `deny`, then with `forbid` in the 10 blocks. Clippy, as in fact 5, and `cargo build` pass with `forbid`. No derive or macro in the product crates emits an `#[allow]` of a forbidden lint.
7. Items 073 and 074. Neither adds a use of the six lints to `crates/*/src` (`git diff main...<branch> -- 'crates/*/src'` with fact 2's pattern finds nothing). Item 073 changes `crates/orq-cli/src/answer.rs`, `argv.rs` and `main.rs` (7 lines, not the first 8) and adds 14 lines to `crates/orq-core/src/lib.rs`. Item 074 rewrites `crates/orq-arch/src/lib.rs`: its module comment grows to five `//!` lines and code follows. Item 074's review round (4626145, 0d78219, lock closed at 1cd9216) adds `.strip_prefix("use::").unwrap_or(path)` to `crates/orq-arch/src/lib.rs` (`unwrap_or` is not `unwrap_used`), 19 lines to `crates/orq-arch/tests/sources.rs` and one Limits line to its doc; fact 2's pattern still finds nothing at 1cd9216. In a scratch copy with both branches' diffs applied over d77adff and this item's change on top, the `orq-arch` block placed after the new module comment: fmt and clippy pass. `cargo test -p orq-core -p orq-arch --locked` passes: 518 tests with 074 at e1d4a89, and 519 with 074 at 1cd9216 (re-run in review), item 074's `sources.rs` scans included. The 19 `orq-cli` test files whose names hold `lock`, `queue` or `closed` pass too (81 tests). The block holds no name that item 074's core scan refuses and no `cfg(test)` or `#[test]`.
8. Sizes after `cargo fmt` (`git diff --numstat`): 9 lines added in each of the 9 roots outside `orq-core` (81); `crates/orq-core/src/lib.rs` +19 −2 (the block and `Sha::forty_zeros`), `item_lock.rs` +4 −3, `queue_loop.rs` +9 −5. Product code: 113 added, 10 removed. Docs: 1 line added (step 5) and 2 lines rewritten in place (steps 6 and 7).
9. Item 074's Limits L7 says "No crate has a `build.rs`" (`docs/items/item-074-arch-guardrails.md:129` at 1cd9216). `crates/orq-cli/build.rs` exists at d77adff and at 1687ad5. This item does not change item 074's file; the orchestrating session notes it.

## Choices

1. Why each rewrite changes no behavior (choice 9).
   - The two loops: `let mut n = 0; loop { n += 1; let final_try = n >= ITEM_LOCK_TRIES; … }` makes the same passes as `for n in 1..=ITEM_LOCK_TRIES { let final_try = n == ITEM_LOCK_TRIES; … }`. `n` runs 1, 2, …, and on each pass `>=` and `==` agree up to 20, where every arm returns (fact 3). The two forms differ only if `ITEM_LOCK_TRIES` were 0: the `for` would make no pass and panic, and the `loop` makes one final pass. The constant is 20. The same holds for `take` and `QUEUE_LOCK_TRIES`. `n` and `take` stay `u32`, inferred from the constant.
   - The drain check: `a && b && let Some(r) = c` evaluates `a`, then `b`, then `c`, in the order of today's `a && b` then `c.expect()`. `c` is always `Some` there (fact 3).
   - `Sha::forty_zeros` builds the value `Sha::parse` builds for 40 `0`s: `digits` holds `b'0'` 40 times then zeros, and `len` is 40 (`crates/orq-core/src/lib.rs:120-125`). `Sha`'s derived `PartialEq` and `Debug` read only those fields. The helper is private: `orq-core`'s interface does not change.
2. Why no `clippy.toml` setting (choice 4). `allow-unwrap-in-tests` and its siblings matter only where a lint applies to test code. A crate-root block in `src/lib.rs` or `src/main.rs` never reaches `tests/`, and no crate has tests in `src/` (item 074).
3. Why not a new error path in place of each panic. A `Refusal` built after a loop that cannot end there would be code no test can reach, with a text nobody reads. The `loop` form lets the compiler prove the point instead.

## Change

Every step anchors on the quoted text. Line numbers are at d77adff.

1. The block. Put this exact block in each of the 10 product crate roots:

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

   - In `crates/orq-core/src/lib.rs`, `crates/orq-arch/src/lib.rs` and the `src/lib.rs` of `orq-adapter-git`, `orq-adapter-github`, `orq-adapter-item-files`, `orq-adapter-journal`, `orq-adapter-notify` and `orq-adapter-shipcraft`: right after the last `//!` line of the module comment.
   - In `crates/orq-adapter-agent/src/lib.rs`, which has no module comment: as its first lines, before `use orq_core::{`.
   - In `crates/orq-cli/src/main.rs`: right after item 063's block, whose last line is `)]` after `reason = "write through say or show, which ignore a failed write (item 063)"` (choice 8). Item 063's block does not change.
2. `crates/orq-core/src/lib.rs`:
   - In `impl Sha`, after `parse` (after `Some(Sha { digits, len })` and its closing `}`), add:

     ```rust

         /// Forty `0` digits, as `Sha::parse` reads them; infallible (item 075).
         fn forty_zeros() -> Sha {
             let mut digits = [0u8; 64];
             for digit in digits.iter_mut().take(40) {
                 *digit = b'0';
             }
             Sha { digits, len: 40 }
         }
     ```
   - In `Notice::pending`, `head: Sha::parse("0000000000000000000000000000000000000000")` and the next line `.expect("forty zeros are a sha"),` become `head: Sha::forty_zeros(),`.
3. `crates/orq-core/src/item_lock.rs`, in `take_item_lock_with`:
   - `for n in 1..=ITEM_LOCK_TRIES {` and the next line `let final_try = n == ITEM_LOCK_TRIES;` become `let mut n = 0;`, `loop {`, `n += 1;`, `let final_try = n >= ITEM_LOCK_TRIES;`;
   - the line `unreachable!("the last try always returns")` is deleted. The loop body does not change.
4. `crates/orq-core/src/queue_loop.rs`:
   - in `take_queue_lock`, `for take in 1..=QUEUE_LOCK_TRIES {` becomes `let mut take = 0;`, `loop {`, `take += 1;`; `let last = take == QUEUE_LOCK_TRIES;` becomes `let last = take >= QUEUE_LOCK_TRIES;`; the line `unreachable!("the last take returns")` is deleted;
   - in `queue_loop`, `if run.stopping.is_some() && run.alive() == 0 {` and `return Err(run.stopping.take().expect("stopping"));` become:

     ```rust
         if run.stopping.is_some()
             && run.alive() == 0
             && let Some(refusal) = run.stopping.take()
         {
             return Err(refusal);
         }
     ```
5. `docs/architecture.md`, `## Rules`: after the rule (added by item 074) that starts

   ```markdown
   - Tests live in each crate's `tests/` folder
   ```

   add this line:

   ```markdown
   - Product code does not unwrap, expect or panic: each product crate's root forbids clippy's `unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo` and `unimplemented`, and GitHub's lint job runs clippy (item 075, spec-06 point 1). Tests may panic.
   ```
6. `docs/specs/spec-06-environment-contract.md`, point 1's line that starts `Enforced by: item 057 (E3)` (item 073 rewrites that line, so anchor on the text): the text

   ```markdown
   for a failed write to stderr or stdout. Item 057 freezes
   ```

   becomes

   ```markdown
   for a failed write to stderr or stdout; item 075 for `unwrap`, `expect` and `panic!` in product code (clippy forbids them at each product crate root). Item 057 freezes
   ```
7. `docs/items/item-057-argv-utf8.md`, choice 4 (line 88): the text

   ```markdown
   , except item 063's crate attribute in `orq-cli`, which `[lints] workspace = true` cannot express per crate;
   ```

   becomes

   ```markdown
   , except the crate-root attributes of item 063 (in `orq-cli`) and item 075 (in every product crate root), which `[lints] workspace = true` cannot express per crate or keep out of tests;
   ```

Nothing else changes: no `Cargo.toml`, `Cargo.lock`, `clippy.toml`, test or ADR, and no spec or item file but the two lines of steps 6 and 7.

## Limits and open points for later items (not tested here)

- L1: panics the six lints do not see: `assert!`, `assert_eq!`, `assert_ne!` and `debug_assert*`, which panic and exit 101 as `panic!` does but which `clippy::panic` does not cover (none in `crates/*/src` at d77adff, 7fa0836 or 1cd9216; criterion 4 checks the base, open decision (b) reviews them with indexing); indexing and slicing (fact 4); `RefCell::borrow_mut` on a cell already borrowed (`crates/orq-core/src/slotted.rs:259` and 264); arithmetic overflow in a debug build; `copy_from_slice` and `Vec::remove` with a bad length or index (2 calls: `crates/orq-core/src/pack.rs:123`, `crates/orq-adapter-item-files/src/lib.rs:47`); deep recursion (`crates/orq-adapter-shipcraft/src/lib.rs:509` and 520); panics inside the standard library or a dependency. spec-06 point 1's "never exits 101" still rests on review for those.
- L2: only GitHub's `lint` job runs clippy (`.github/workflows/ci.yml:28-29`), and AGENTS.md asks each session to run it (lines 29-30). The commit hook, `shipcraft ci` and the test suite do not. A local commit with a new `unwrap` passes until the PR's lint job.
- L3: a new product crate gets no block unless its PR adds it (open decision (a)).
- L4: `build.rs` (choice 7) and code generated by external macros are not covered.

## Acceptance criteria (countable)

The mechanical lane adds no test. Each criterion is a check the session runs, or a fact of the diff.

1. `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass.
2. Each of the 10 roots of Change step 1 holds the block exactly once, and `crates/orq-cli/src/main.rs` still starts with item 063's block after its module comment.
3. With `let _ = Some(1).unwrap();` put in a function of `crates/orq-adapter-notify/src/lib.rs`, the clippy command of criterion 1 fails naming `clippy::unwrap_used`; the line is then removed (a manual check, not committed).
4. `grep -rnE '\.unwrap\(\)|\.expect\(|panic!|unreachable!|todo!|unimplemented!|assert(_eq|_ne)?!|debug_assert' crates/*/src` prints nothing (run at the base first: a hit there is a use this item does not list, and the session stops, choice 1), and `grep -rnE '#\[allow\(clippy::(unwrap_used|expect_used|panic|unreachable|todo|unimplemented)' crates/*/src` prints nothing.
5. In one run, `env -u ORQ_SESSION cargo test --workspace --locked` passes (the session runs under orq, which sets the marker; after item 073 the suite also clears it itself, 073's choice 5) with no test changed. Every crate's root changes, so every crate's tests are affected (fact 5: 1,140 tests, about 9 minutes).
6. `git diff --stat` against the base lists only the 10 roots, `crates/orq-core/src/item_lock.rs`, `crates/orq-core/src/queue_loop.rs`, `docs/architecture.md`, `docs/specs/spec-06-environment-contract.md` and `docs/items/item-057-argv-utf8.md`. No file under `crates/*/tests` or `.shipcraft/` changes.

## Expected size

No test case is added and no locked case changes: 0 cases, far under the caps of 24 and 40.

Product lines (fact 8): 113 added and 10 removed, about 163 at 1.44x, plus 3 docs lines (1 added, 2 rewritten). Far under the 1,000-line split rule, so no split. 81 of the added lines are the same 9-line block in 9 roots.
