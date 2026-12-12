# ADR-011 amendment: the support layer is `orq-platform`, built in two items

Date: 2026-12-12. Status: approved by the owner on 2026-12-12 (the architecture plan, delegated to the orchestrating session).

Implementation at main: partly implemented: item 077 added the crate `orq-platform` in the layer `support` and its one `links` module; item 091, which moves the rest of the OS-specific code into it and checks the workspace on Windows, is planned.

## Change to the Decision section

Add the items below. Where they disagree with the Decision, they replace it; every other item of the Decision stays as it is.

- The support layer's crate is `orq-platform` (library `orq_platform`), in a blueprint layer `support` with `may_depend_on = []` and `external = ["libc"]`. The layers `adapters` and `entry` add `support` to their `may_depend_on`; the `app` layer of ADR-012 adds it when item 080 creates that layer. This answers the open question "What is the support layer's crate named?".
- Planned item 077 is done in two items. Item 077 creates the crate with the whole interface below, moves the two `links.rs` copies into it as one `orq_platform::links`, and adds `cargo check -p orq-platform` to the Windows job. Item 091 switches every other OS-specific site of the adapters and `orq-cli` to the crate, puts the signal watch behind `cfg(unix)`, adds an `orq-arch` check that refuses `std::os`, `libc`, a `"/bin/…"` literal and a `"/tmp"` literal in any product source outside the support layer, and adds `cargo check --workspace` to the Windows job. So the stage 1 sentence "`cargo check --workspace` on Windows joins that job in planned item 077" now reads "in item 091", and the workspace compiles on Windows from item 091.
- Inside the support layer, each operation has a `#[cfg(unix)]` arm and a `#[cfg(not(unix))]` arm, not `#[cfg(windows)]`. `not(unix)` covers Windows and every other target, so the crate compiles everywhere with no third arm. The Unix arm is the code it replaces, call for call.
- An operation that can fail returns `std::io::Result`. Before stage 2, its Windows arm returns `orq_platform::unsupported()`: kind `Unsupported`, text `not supported on Windows yet; use WSL` (`orq_platform::UNSUPPORTED`). Each caller wraps it as it wraps any other I/O error, so the user reads the WSL text, never a panic.
- Four probes answer a value, not an error, and on Windows they answer the safe one: `is_executable` is `false`, `exit_signal` is `None`, `no_such_process` is `false` (the folder is kept as alive) and `hangup_ignored` is `false`. Before stage 2 no run reaches them on Windows, because an earlier step of each caller refuses first. That earlier refusal does not always name WSL: `orq run --notify=<path>` refuses on the path's form first (item 091, L6).
- The inventory of the Context section missed four Unix-only uses, which the support layer also owns: the non-blocking open (`O_NONBLOCK`) of the answers FIFO, `arg0` on the agent's command, the hard-link count (`nlink`) of the queue file and the exit signal of a child (`ExitStatusExt::signal`).
- Raw argv bytes need no support function. `orq-cli` reads them with `OsStr::as_encoded_bytes`, which is portable and on Unix gives the same bytes as `OsStrExt::as_bytes` (item 091). The Decision item that lists "raw argv bytes" among what the layer owns is met by that portable call.
- Between items 077 and 091, `/bin/kill` is written in `orq-platform` and still in three adapters (agent, notify, journal). The Decision's "one implementation" holds from item 091.
- The short temp folder for claude sessions stays the canonical `/tmp` on Unix, through `orq_platform::short_temp_dir`. This replaces the sentence of the ADR-002 amendment that says the place of `ClaudeTmp` changes with item 077: only where the code lives changes.
- Outside the support layer, the one `cfg` before stage 2 stays the signal watch in `orq-cli`, behind `cfg(unix)`, as the Decision says. On other targets `orq run` and `orq queue` refuse with the WSL text before they start anything. `orq-arch` does not scan for `cfg` (item 091).

## Why

ADR-011 named one item for the whole support layer. A prototype of all of it, every call site switched, came to about 1,050 product lines at the project's 1.44x estimate, over its 1,000-line split rule, so the work splits where it splits naturally: the crate and its interface first, then the callers and the check that keeps OS-specific code out of the rest of the workspace. The crate cannot return the core's error types, because it depends on nothing in the workspace, so `std::io::Result` is the shared shape and every caller already knows how to word it. `cfg(not(unix))` keeps the crate building on any target without a third arm that nobody tests.

## Consequences

- The Windows job checks `orq-core` and `orq-platform` from item 077, and the whole workspace from item 091. The Consequence "catches workspace code that does not compile there from item 077" now reads "from item 091".
- The interface is shaped on POSIX: `signal_group` returns the exit status of `/bin/kill`, `owner` returns a uid, `exit_signal` and `GroupSignal` use POSIX signals. Stage 2 is expected to change some signatures, not only the Windows arms, and its ADR or amendment says how.
- No test runs on Windows before stage 2: the Windows arms are checked by compilation only.
