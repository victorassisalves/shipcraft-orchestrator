# Item 005: The agent runner port and the minimal phase prompt (0.1 Pilot)

Status: proposal by Claude for the RED. From the roadmap's walking skeleton ("Start a headless agent session per phase with the role's agent, model and effort"), item 004's `docs/agents/README.md` and samples, spec-03, ADR-002, ADR-004, ADR-007 and ADR-009. Item 003 is merged on main (PR #8, b1cdc6c) and item 004 too (PR #9, c95f90c); this item branches from there.

## Discovery card

- Problem: `orq run --dry-run` plans a run but nothing can start a session. Item 004 measured four traps in starting codex and claude headless. Codex waits forever on an open standard input. Killing codex leaves the commands it started running. Codex's last message comes only from a file it writes. A session would inherit Shipcraft's hook variables from orq. No phase prompt exists either, and AGENTS.md requires the frozen interface in every one.
- Success signal: in tests whose fakes replay item 004's real output, one call starts a RED with codex and one starts a GREEN with claude, each with the argv `docs/agents/README.md` gives. Each call returns the exit code, the final message, the tokens and the cost. A session that hangs is killed soon after its timeout, together with its process group (best effort: a descendant that moved to another group or session is not reached). Nobody types a prompt.
- Out of this item: `orq run` without `--dry-run` and any change to `orq-cli` (item 006); reading `.shipcraft/briefs/<phase>.md` and the item file from disk, and choosing the timeout (item 006); git, `shipcraft red`, and the handover steps after codex's sandbox (`git add`, `git commit`); the attempt journal; the full context pack of spec-03 (discovery card, existing tests, diary, a repair's GREEN report); `--max-budget-usd`; skipped permissions; session ids and resume; review sessions (`shipcraft pr` runs them); agents other than codex and claude; following descendants that leave the session's process group; removing the host session's variables (`CLAUDECODE`, `CLAUDE_CODE_*`, `CLAUDE_EFFORT` and the like) from the child's environment; forwarding Ctrl-C on orq to the sessions' process groups.

## Choices this item makes where the spec is silent

Each is the plainest reading. Change the item before the RED if one is wrong.

1. The prompt is the minimum AGENTS.md asks for, in a fixed order: the phase line, the phase brief, the item, the frozen interface, the environment variable names and the last line. The prompt holds nothing else. The phase line and the brief come first and name no item, so every prompt of a phase starts with the same text and the prompt cache is reused (spec-03, ADR-007). The context pack of spec-03 extends this text later and keeps that order.
2. The prompt is built in `orq-core` as a pure value from texts the caller gives. Reading the brief file and the item file is the caller's job (item 006). `ItemSpec` holds no path, so the caller passes the item file's path as it shows it.
3. An item with no frozen interface, or a blank one, still gets a prompt: one line says the item has none. `dry_run` already refuses that case on the behavior lane, so the composer does not check the lane again.
4. Environment variables are named, never valued (spec-03: "No secret value enters a pack"). The composer takes names only. Each entry is cut at its first `=`, so a `NAME=value` passed by mistake loses its value. Names are sorted and listed once each.
5. orq starts two agents, `codex` and `claude`, matched exactly and case-sensitively. Any other agent name is refused before anything starts. ADR-002 wants an agent to be data; this item hard-codes the two command lines item 004 measured, and a later item may move them into configuration without changing the argv these cases check.
6. The argv depends on the role (agent, model and effort) and the request, never on the phase. A codex GREEN gets the same argv shape as a codex RED. Whether codex can finish a GREEN inside its sandbox is a later item's concern.
7. The permission mode has one value, `Auto`: `-s workspace-write` for codex and `--permission-mode auto` for claude (item 004, ADR-009). Skipped permissions come with the worktree and the autonomy levels, as a new variant.
8. The prompt is the last argv element, with no `--` before it, as item 004 ran it. The adapter therefore refuses a prompt that could be read as something else: an empty prompt, one that starts with `-` (a flag, or `-`, which is "read standard input" to codex), and one with no whitespace (a single word such as `resume`, `fork`, `review` or `help`, which codex and claude read as a subcommand). A prompt the composer builds is never refused.
9. `run` returns `Err` only when no process was started. Once the program has started, `run` returns `Ok(SessionEnd)`, whatever the exit code, the output or the timeout: the session may have changed files, and the caller (and later the journal) must see that it ran. Whether the phase is done is never read from the session's output. orq reads that from git and `shipcraft status` ("An agent's message is not a fact").
10. Token counts are kept as each agent reports them, with no conversion. Codex's `input_tokens` includes its cached input; claude's `input_tokens` excludes cache reads and writes. The numbers report (roadmap, "Numbers per item") decides how to add them up.
11. Only claude reports a cost (`total_cost_usd`). Codex sessions have none.
12. No session id is kept yet. orq never resumes a session (one fresh session per phase, ADR-002), but the attempt journal will record the session (ADR-007: "phase, session, times, result, tokens"; the roadmap's attempt store lists it). This item leaves it out only because nothing in it reads the id. The journal item adds it to `SessionEnd` with a new builder method and accessor, from claude's `session_id` and codex's `thread.started` `thread_id`, both present in item 004's samples.
13. Each session runs in its own process group. When the session's process ends, whether by itself or after the timeout's kill, orq kills its whole process group. This is best effort: everything that stays in the group is killed (item 004: `sleep 120` kept running after codex alone was killed), but a descendant that moved to another group or session (`setsid`, or a command codex puts in its own process group) is not reached. The codex 0.171.0 binary holds `process_group` code of its own (its strings name `utils/pty/src/process_group.rs`), so whether its shell commands stay in the session's group is measured in item 006's first live run (`ps -o pid,ppid,pgid,sess` while codex runs a `sleep`); following descendants outside the group, for example by walking `ps -A -o pid=,ppid=`, is a follow-up.
14. Codex's `-o` file goes in a new directory under the system temporary directory (`std::env::temp_dir()`), never in the working directory, where the RED would see it and could commit it. orq removes the directory after the run.
15. The child's environment is orq's environment minus every variable whose name starts with `SHIPCRAFT_` (case-sensitive), so a session never inherits Shipcraft's hook state. This item removes only `SHIPCRAFT_*`; a later item may remove more (the host session's `CLAUDECODE`, `CLAUDE_CODE_*` and the like, which orq inherits when it runs inside Claude Code and which can change a worker session's behavior) without changing a case here. A test cannot change its own environment (`env::set_var` is unsafe in edition 2024), so the adapter has `with_environment` to set the base environment explicitly, and the inherited path is tested in a child run of the test binary, with the variable set on that child only.
16. Types that will grow (`PhasePrompt`, `SessionRequest`, `SessionEnd`, `Tokens`) have private fields, a constructor or builder methods, and accessors. The constructors enforce what the accessors promise. Where a value's meaning depends on how a session ended (`exit_code`, `timed_out`), the core accessor promises only what `new` was given, and the runner (`AgentRunner::run`) promises the meaning. `Phase` and `PermissionMode` are `#[non_exhaustive]`. The port trait `AgentRunner` never gains a required method.
17. The adapter crate is `orq-adapter-agent`, named for its port. It depends on `orq-core` and `serde_json = "1"`. `serde_json` is already locked at 1.0.154 for `orq-arch`, so `Cargo.lock` gains only the new package.
18. The core says nothing about codex or claude (ADR-004: the core has no knowledge of agents). Its doc comments stay agent-neutral; how `PermissionMode` and the token counts map to each agent is documented on `AgentCli` and under Behavior.

## Behavior

### The phase prompt (`orq-core`)

`PhasePrompt::new(phase, brief, item, item_path)`, with optional `.with_env_names(names)`, prints (`Display`) exactly these lines joined by `\n`, with no trailing newline. No line of the template starts with a space; a blank line in it is an empty line.

````text
You are the <PHASE> session. Follow the phase brief below, for the item after it.

----- .shipcraft/briefs/<phase>.md -----
<brief>
----- end of .shipcraft/briefs/<phase>.md -----

Item <id>: <title>
Item file: <item_path>

----- frozen interface (from the item file: the tests call it, and no phase changes it) -----
<interface>
----- end of frozen interface -----

Environment variables (names only): <names>
Do this phase only, and start no other session.
````

- `<PHASE>` is `RED` or `GREEN`, and `<phase>` is `Phase::name()`: `red` or `green`.
- `<brief>` is the brief text with its trailing `\n` and `\r` dropped and nothing else changed. Leading spaces, blank lines inside it, code fences and lines that look like the markers stay. An empty brief leaves one empty line between the two markers.
- `<id>` and `<title>` are `item.id()` and `item.title()`. `<item_path>` is printed as given.
- `<interface>` is `item.interface()`, unchanged. When it is `None` or `Some("")`, the three lines from `----- frozen interface` to `----- end of frozen interface -----` are replaced by the single line `No frozen interface in the item file.`
- `<names>` are the given names, each cut at its first `=`, with empty results dropped, sorted by byte order and listed once each, joined by `, `. No names (`with_env_names` never called, called with an empty list, or every entry empty) prints `none`. No value ever appears: a `NAME=value` entry contributes `NAME` only.
- The same inputs always give the same text. Two prompts of the same phase share every line through the brief's end marker and the blank line after it.

### Starting a session (`orq-adapter-agent`)

- `AgentCli::run(&request)` runs these checks in order. The first one that fails returns its error, and no program is started:
  1. The agent: `request.role().agent` must be exactly `codex` or `claude`. Any other name, `Codex` and the empty string included, is `ToolError::Refused` with a refusal from `Refusal::new("orq", "unknown agent <agent>", <why>, <next>)` (exactly three lines; the why and the next are in the GREEN's words).
  2. The timeout: `Duration::ZERO` is `Refused`, with what `session timeout is zero`. A timeout so long that the deadline cannot be represented (`Instant::checked_add` gives `None`) means no deadline; it never panics.
  3. The prompt: an empty prompt, one that starts with `-`, or one with no whitespace character is `Refused`, with what `the prompt cannot be passed to <agent> as an argument`.
  4. The directory: `request.dir()` is canonicalized (`std::fs::canonicalize`). If that fails or the result is not a directory, the error is `ToolError::Failed { what: "<agent> session", detail }`, with a detail that names the path as given. This check comes before the start, so a missing directory is never reported as a missing program.
  5. The start. A program that cannot be found is `ToolError::Missing { program }`: `codex` or `claude` from `AgentCli::new()`, or the path as given to `with_programs`. Any other start error, such as an argument list too long, is `Failed { what: "<agent> session", detail }`. `AgentCli::new()` looks `codex` and `claude` up in the PATH of the child's environment (orq's PATH unless `with_environment` gave another). When that environment has no PATH, the lookup is the standard library's default and no case checks it.
- The argv after the program name, each item one element, with `<dir>` the canonical directory and `<prompt>` the request's prompt byte for byte:
  - codex: `exec`, [`-m`, `<model>`], [`-c`, `model_reasoning_effort=<effort>`], `-s`, `workspace-write`, `-C`, `<dir>`, `--json`, `-o`, `<file>`, `<prompt>`.
  - claude: `-p`, `--permission-mode`, `auto`, `--output-format`, `json`, [`--model`, `<model>`], [`--effort`, `<effort>`], `<prompt>`.
  - A bracketed pair is left out when the role's model or effort is `None`, or is a string that is empty or only whitespace. A model or effort that is not blank is passed as given, surrounding spaces included. orq fills in no default.
  - `<file>` is an absolute path inside a new directory that orq creates under `std::env::temp_dir()` for this session only, after checks 1 to 4 pass and before the start. orq removes that directory and the file after the run, whatever the outcome, a failed start (`Missing` or `Failed`) and a timeout included.
  - No element is ever `resume`, `--resume`, `--continue`, `--last` or `fork`. The phase changes nothing in the argv.
- The process: its working directory is `<dir>`; standard input is `/dev/null` (never inherited from orq: `Command::spawn` inherits it by default); standard output and standard error are piped and read while the session runs, so output larger than a pipe buffer on either never blocks it; it runs in a new process group (`std::os::unix::process::CommandExt::process_group(0)`, which is safe).
- The environment: the base is orq's environment (from `new` or `with_programs`) or exactly the variables given to `with_environment`, with nothing of orq's added. Every variable whose name starts with `SHIPCRAFT_` (case-sensitive) is removed from it. This item adds and removes nothing else.
- The timeout counts from the start. When it passes, orq kills the whole process group with SIGKILL, with no unsafe code, by running exactly `/bin/kill -s KILL -- -<pgid>` (this form works with macOS's kill and with procps' kill on the Linux CI, where `/bin` is `/usr/bin`), with standard input, output and error all null so a `No such process` never reaches orq's output. When the process ends by itself, orq also kills what remains of its group the same way. orq sends this kill once per session, ignores its failure, and never retries it. After the kill, orq waits at most 2 s for the end of the output, then stops waiting and builds the `SessionEnd` from what it read, so a leftover process outside the group that still holds a pipe never keeps `run` from returning.
- Accepted risk: the group's kill comes after the leader is reaped, because the standard library cannot wait without reaping. If the group is empty by then and its number was reused by a new group, the kill can reach that group. The window is a few milliseconds and is accepted.
- The `SessionEnd`, read from what the session printed:
  - `exit_code` is the exit code, or `None` when a signal ended the process (the timeout's kill among them, and a signal the session sent itself). `timed_out` is true only when orq's timeout kill ended the session.
  - codex: standard output is JSON lines. A line that is not a JSON object is skipped, and so is an event of an unknown type. The tokens come from the `usage` of the last `turn.completed` event: `input_tokens` is input, `cached_input_tokens` is cache read, `cache_write_input_tokens` is cache write, `output_tokens` is output and `reasoning_output_tokens` is reasoning. A missing number, or one that is not an unsigned integer, counts as 0, and every count is 0 when no `turn.completed` event was printed. If the last turn event (`turn.completed` or `turn.failed`) is `turn.failed`, the error is its `error.message`. When that message is missing, not a string, or empty, the error is `codex reported turn.failed with no message`. The final message is the content of the `-o` file. A file that is missing, empty or only whitespace gives no final message. The cost is always `None`. Codex's input count includes its cached input.
  - claude: standard output must be one JSON object with `"type": "result"`. Its `usage` gives the tokens: `input_tokens` is input, `cache_read_input_tokens` is cache read, `cache_creation_input_tokens` is cache write, `output_tokens` is output and `output_tokens_details.thinking_tokens` is reasoning, read under the same rules as codex. Claude's input count excludes cache reads and writes. `total_cost_usd` is the cost; when it is missing or not a number, the cost is `None`. When `is_error` is true, the error is `result` (or `claude reported is_error with no result` when `result` is missing, not a string or blank) and there is no final message. Otherwise the final message is `result` and there is no error.
  - Output that cannot be read (codex with no `turn.completed` or `turn.failed` event, or claude with no result object) sets the error to `<agent> output cannot be read: <reason>`. When standard error has a line that is not blank, the error goes on with `; stderr: <the last such line, trimmed>`. Only this error gets the stderr suffix. The reason is in the GREEN's words. After a timeout, missing output is not an error: the error stays `None` unless a `turn.failed` or an `is_error` result was printed.
  - Output that is not UTF-8 is read lossily.
- `SessionEnd`'s builder methods enforce its accessors. `with_final_message` drops trailing whitespace, and an empty result means no final message. `with_error` trims both ends, and an empty result means no error. `with_cost_usd` keeps only a finite value that is not negative. A later call of a builder method replaces the earlier value.

### Limits and open points for later items (not tested here)

- Linux limits one argument to 128 KiB (`MAX_ARG_STRLEN`); a longer prompt fails to start (`Failed`). The minimal prompt never gets there, but item 006 sizes the spec-03 context pack under it. Moving the prompt to codex's standard input later would change the argv these cases lock, so it would be a new item.
- Whether codex may write its `-o` file under `temp_dir()`, outside its `-s workspace-write` sandbox, was not measured by item 004 (the file is likely written by codex's own process, not a sandboxed command). Item 006's first live run confirms it; the fallback is a directory beside the worktree.
- `process_group(0)` takes each session out of the terminal's foreground group, so Ctrl-C on orq does not reach the sessions. Item 006 kills the running session's group when orq is interrupted.
- When tests run as threads of one process (`cargo test`), a fake written and started at once can hit `ETXTBSY` (Text file busy) on Linux. Under nextest (one process per test: the hook and CI) it does not happen. Item 003's fakes share the pattern.
- Corrected by item 058: orq looks up the agent program itself (relative paths against orq's working directory, PATH without relative or empty entries); `Missing` carries the absolute path for a path, and a found program that cannot start is `Failed`.

### Samples the fakes replay

Tags say where each sample comes from.

- Live, item 004 (codex-cli 0.171.0, Claude Code 2.1.332, macOS, 2026-12-05), copied from `docs/agents/samples/` into `crates/orq-adapter-agent/tests/fixtures/` under the same names: `codex-red-events.jsonl`, `codex-red-last-message.txt`, `codex-timeout-events.jsonl`, `codex-unknown-model-events.jsonl`, `codex-unknown-model-stderr.txt`, `claude-green-result.json`, `claude-unknown-model-result.json` and `claude-unknown-model-stderr.txt`. The values the tests compare:
  - `codex-red-events.jsonl`: last line `{"type":"turn.completed","usage":{"input_tokens":181037,"cached_input_tokens":154368,"cache_write_input_tokens":0,"output_tokens":868,"reasoning_output_tokens":143}}`.
  - `codex-red-last-message.txt` starts with `Added the two tests and zero-returning stub.` and has no trailing newline.
  - `codex-unknown-model-events.jsonl`: last line `{"type":"turn.failed","error":{"message":"The 'no-such-model-x' model is not supported when using Codex with a ChatGPT account."}}`. It also holds an `error` event and an item of type `error`, which are not turn events.
  - `codex-timeout-events.jsonl`: `thread.started`, `turn.started`, one agent message and one `command_execution` started (`sleep 120`); no turn event.
  - `claude-green-result.json`: `is_error` false, `result` starting with `The GREEN for item 900 is committed, and its lock is closed.`, `total_cost_usd` 0.5826468, usage input 10, cache read 309274, cache creation 62569, output 1010, thinking 59.
  - `claude-unknown-model-result.json`: `is_error` true, `total_cost_usd` 0, zero usage, `result` `There's an issue with the selected model (no-such-model-x). It may not exist or you may not have access to it. Run --model to pick a different model.`
  - `claude-unknown-model-stderr.txt`: last line `[claude-code:unrecognized_model] {"model":"no-such-model-x","query_source":"sdk"}`. `codex-unknown-model-stderr.txt`: the one line `Reading additional input from stdin...`.
- Live: `.shipcraft/briefs/red.md` and `.shipcraft/briefs/green.md` (written by Shipcraft 2.95.0), copied as `crates/orq-core/tests/fixtures/brief-red.md` and `brief-green.md`.
- Made for this item, not captured: `codex-failed-no-message.jsonl` (the unknown-model events with an empty line and a `not json` line inserted before the last line, and the last line replaced by `{"type":"turn.failed","error":{}}`), `empty.txt` (no bytes) and `blank-line.txt` (one `\n`).

## Frozen interface

Additions only. Everything items 001 to 003 froze stays as it is.

Crate `orq-core`, exported at the crate root, still with no dependency:

```rust
use std::fmt;
use std::path::Path;
use std::time::Duration;

/// A phase a session does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Phase {
    Red,
    Green,
}
impl Phase {
    /// "red" or "green": the brief is `.shipcraft/briefs/<name>.md`.
    pub fn name(self) -> &'static str;
}

/// The prompt of a phase session, in the order under Behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhasePrompt { /* private fields */ }
impl PhasePrompt {
    /// `brief`: the text of `.shipcraft/briefs/<phase>.md`; `item_path`: the item file, as the caller shows it.
    pub fn new(phase: Phase, brief: &str, item: &ItemSpec, item_path: &str) -> PhasePrompt;
    /// Names only: each entry is cut at its first `=`; empty ones are dropped; sorted, each once.
    pub fn with_env_names(self, names: &[&str]) -> PhasePrompt;
}
impl fmt::Display for PhasePrompt {} // the prompt, lines joined by "\n", no trailing newline

/// The permission a session runs with. Each agent runner maps it to its agent's own flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermissionMode {
    /// The agent's automatic mode, as item 004 measured it (ADR-009).
    #[default]
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRequest { /* private fields */ }
impl SessionRequest {
    /// Permission mode `Auto`. The accessors return exactly what was given.
    pub fn new(role: &Role, phase: Phase, dir: &Path, prompt: &str, timeout: Duration) -> SessionRequest;
    pub fn with_permission(self, mode: PermissionMode) -> SessionRequest;
    pub fn role(&self) -> &Role;
    pub fn phase(&self) -> Phase;
    pub fn dir(&self) -> &Path;
    pub fn prompt(&self) -> &str;
    pub fn timeout(&self) -> Duration;
    pub fn permission(&self) -> PermissionMode;
}

/// Token counts as the agent reports them, with no conversion. `Default` is all zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens { /* private fields */ }
impl Tokens {
    pub fn new(input: u64, cache_read: u64, cache_write: u64, output: u64, reasoning: u64) -> Tokens;
    pub fn input(&self) -> u64;
    pub fn cache_read(&self) -> u64;
    pub fn cache_write(&self) -> u64;
    pub fn output(&self) -> u64;
    pub fn reasoning(&self) -> u64;
}

/// How a session ended. Not `Eq`: the cost is a float (never NaN, see `with_cost_usd`).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionEnd { /* private fields */ }
impl SessionEnd {
    /// No final message, no error, zero tokens, no cost.
    pub fn new(exit_code: Option<i32>, timed_out: bool) -> SessionEnd;
    /// Trailing whitespace dropped; empty after that leaves `final_message()` `None`.
    pub fn with_final_message(self, text: &str) -> SessionEnd;
    /// Trimmed; empty after that leaves `error()` `None`.
    pub fn with_error(self, text: &str) -> SessionEnd;
    pub fn with_tokens(self, tokens: Tokens) -> SessionEnd;
    /// Kept only when finite and not negative; otherwise `cost_usd()` is `None`.
    pub fn with_cost_usd(self, usd: f64) -> SessionEnd;
    /// As given to `new`.
    pub fn exit_code(&self) -> Option<i32>;
    /// As given to `new`.
    pub fn timed_out(&self) -> bool;
    pub fn final_message(&self) -> Option<&str>;
    pub fn error(&self) -> Option<&str>;
    pub fn tokens(&self) -> Tokens;
    pub fn cost_usd(&self) -> Option<f64>;
}

/// Port: starts one headless agent session and waits for its end. Never gains a required method.
pub trait AgentRunner {
    /// `Err` only when no process was started; once started, always `Ok`. In the `SessionEnd`,
    /// `exit_code()` is `None` when a signal ended the process (the timeout's kill among them),
    /// and `timed_out()` is true only when the runner's own timeout kill ended the session.
    fn run(&self, request: &SessionRequest) -> Result<SessionEnd, ToolError>;
}
```

New crate `orq-adapter-agent` (depends on `orq-core` and `serde_json = "1"`):

```rust
/// Starts codex and claude headless. `PermissionMode::Auto` is `-s workspace-write` for codex
/// and `--permission-mode auto` for claude. Tokens as each agent reports them: codex's input
/// includes its cached input; claude's input excludes cache reads and writes.
pub struct AgentCli { /* private fields */ }
impl AgentCli {
    /// `codex` and `claude` from the PATH of the child's environment (`Missing { program: "codex" }`
    /// or `"claude"`); the child gets orq's environment minus every `SHIPCRAFT_*` variable.
    pub fn new() -> AgentCli;
    /// Runs these programs; a missing one is `Missing { program: <that path> }`.
    pub fn with_programs(codex: &Path, claude: &Path) -> AgentCli;
    /// The child's base environment is exactly these variables, minus every `SHIPCRAFT_*` one.
    pub fn with_environment(self, vars: &[(&str, &str)]) -> AgentCli;
}
impl Default for AgentCli {} // AgentCli::new()
impl orq_core::AgentRunner for AgentCli {}
```

`orq-cli` does not change.

Blueprint change: `[layers.adapters] crates = ["orq-adapter-agent", "orq-adapter-item-files", "orq-adapter-shipcraft"]`. The PR names ADR-002, ADR-004 and ADR-009. The RED commit carries the new manifest (with `[lints] workspace = true`), `Cargo.lock` (only the new package is added), this blueprint change and the stubs, so the locked control `every_crate_follows_the_blueprint` keeps passing at the RED. A scratch copy of main with these stubs passes `cargo check --offline --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings` and the `orq-arch` tests.

Tests live in new files: `crates/orq-core/tests/phase_prompt.rs` and `crates/orq-core/tests/session_types.rs` (pure, no process), and `crates/orq-adapter-agent/tests/argv.rs`, `outputs.rs` and `process.rs` (a fake `codex` and a fake `claude`, through `AgentCli::with_programs`, except criterion 23's child, which uses `AgentCli::new()`). Fixtures go under each crate's `tests/fixtures/`, inside `test_globs`, and are locked with the tests. No test runs a real agent, Shipcraft, git host or network. No locked file of items 001 to 003 is touched.

How the fakes and temporary folders are built, so the tests behave the same on macOS and on the Linux CI (`ubuntu-latest`):

- Temporary folders go under `env!("CARGO_TARGET_TMPDIR")`, one per test, made with the standard library only and canonicalized at creation. The project folder's name has a space (`project with spaces`).
- A fake is a POSIX `sh` script written at test time and made executable (mode 755). It never holds sample text: it prints fixtures by absolute path with `/bin/cat`, and it calls every other program by absolute path too (`/usr/bin/env`, `/bin/ps`, `/bin/sleep`, `/bin/kill`), all present on both systems. Every path written into a script is single-quoted, with each `'` written `'\''`. In order, it:
  - records its arguments one file per argument, which keeps argument boundaries even when an argument holds a newline: `n=0; for a in "$@"; do n=$((n + 1)); printf '%s' "$a" > "$rec/arg.$n"; done; printf '%s\n' "$n" > "$rec/argc"`;
  - records `pwd -P` into `$rec/cwd`, `/usr/bin/env` into `$rec/env`, `$$` into `$rec/pid` and `/bin/ps -o pgid= -p $$` into `$rec/pgid`;
  - reads its standard input to the end with `/bin/cat > "$rec/stdin"`;
  - the codex fake finds the `-o` value by walking its arguments (`while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done`) and, when the case gives a last-message fixture, copies that fixture there with `/bin/cat`;
  - prints the stdout fixture or fixtures and the stderr fixture or fixtures (`>&2`), runs the case's extra lines (a background `( /bin/sleep 3; printf late > "$rec/marker" ) &`, a foreground `/bin/sleep 300`, or `/bin/kill -s KILL $$`), and exits with the case's code.
  This script was tried under `/bin/sh` with a driver that reads both pipes while it waits: a 120 KB stdout, a prompt holding quotes, `$HOME`, backticks and newlines recorded byte for byte, the group id equal to the pid, an empty stdin record, and no marker after the group was killed. A first driver that waited before reading hung on the 120 KB output. That is the deadlock criterion 14 guards.
- "A fake never ran" means `$rec/argc` does not exist.
- Directories are compared after canonicalizing both sides: `pwd -P` prints the real path, and a macOS temporary folder may sit behind a symbolic link.
- A test sets no environment on its own process. Criterion 22 uses `with_environment`, and criterion 23 sets variables only on a child run of its own test binary. The other cases use `with_environment(&[("PATH", "/usr/bin:/bin")])`, so a `SHIPCRAFT_*` variable that the commit hook sets while running the tests cannot change them.
- nextest, which runs the tests in the hook and in CI, gives every test process `/dev/null` as standard input (measured in review with cargo-nextest 0.9.152, even with nextest's own standard input an open pipe), so a session that inherits the test's standard input reads its end at once there. Only criterion 23, whose parent holds an open pipe on the child's standard input, can show that orq gives the session `/dev/null` (item 004's first trap).
- The process cases measure time with `std::time::Instant` and wait with `std::thread::sleep`. Their bounds leave wide margins: a 1 s timeout must return within 15 s, and a marker due 3 s after the start is checked 5 s after `run` returns.

## Acceptance criteria (countable)

In `orq-core`, pure:

1. `PhasePrompt::new(Phase::Red, <brief-red.md>, &ItemSpec::new("900", "Gate echo", Lane::Behavior, Some("pub fn gate_echo(x: u8) -> u8;")), "docs/items/item-900-gate-echo.md").with_env_names(&["OPENAI_API_KEY=sk-test-not-a-secret", "ANTHROPIC_API_KEY", "OPENAI_API_KEY"])` prints exactly the layout under Behavior. The brief is the fixture without its final newline, and the names line is `Environment variables (names only): ANTHROPIC_API_KEY, OPENAI_API_KEY`. The test compares the whole text, built from literal lines and the fixture.
2. The GREEN prompt starts with `You are the GREEN session. Follow the phase brief below, for the item after it.`, and its markers name `.shipcraft/briefs/green.md`. Two RED prompts for items `900` and `901` are equal through `----- end of .shipcraft/briefs/red.md -----` and the blank line after it, and differ after.
3. (a) A brief of `"  lead\n\n```sh\nx\n```\n----- fake -----\n\n\n"` stands between the markers as `"  lead\n\n```sh\nx\n```\n----- fake -----"`, and an empty brief leaves one empty line there. (b) An interface that holds a ```` ```rust ```` fence and a `## Not a heading` line is printed as `interface()` returns it. `None` and `Some("   ")` both put the line `No frozen interface in the item file.` where the three interface lines were, followed by a blank line and the names line.
4. (a) Names `["TOKEN=s3cr3t", "PATH", "TOKEN", "A_B=x=y"]` give `Environment variables (names only): A_B, PATH, TOKEN`, and neither `s3cr3t` nor `x=y` appears anywhere in the prompt. (b) No `with_env_names` call, an empty list, and `["", "=v"]` each give `Environment variables (names only): none`.
5. `Phase::Red.name()` is `red` and `Phase::Green.name()` is `green`. `SessionRequest::new` returns the role, phase, directory, prompt and timeout it was given, `permission()` is `PermissionMode::Auto`, and `with_permission(PermissionMode::Auto)` keeps it.
6. (a) `SessionEnd::new(Some(0), false)` has no final message, no error, `tokens()` equal to `Tokens::default()` (every count 0) and no cost. `Tokens::new(1, 2, 3, 4, 5)` returns those five counts from its five accessors in order. (b) `with_final_message("done\n\n")` gives `done`, `"  \n"` gives `None`, and `"  lead"` keeps its leading spaces. `with_error("  boom \n")` gives `boom`, and `""` gives `None`. `with_cost_usd` with NaN, -1.0 or infinity gives `None`, 0.0 gives `Some(0.0)`, and a later call replaces an earlier one.

In `orq-adapter-agent`, the argv and the refusals:

7. A codex role `gpt-6.1-sol` effort `medium`, phase red, with directory `<project>/sub/..` (the test creates `sub`): the fake records exactly 13 arguments: `exec`, `-m`, `gpt-6.1-sol`, `-c`, `model_reasoning_effort=medium`, `-s`, `workspace-write`, `-C`, the canonical project, `--json`, `-o`, a file, the prompt. The file is absolute and outside the project. After `run` returns, neither the file nor its directory exists. The recorded working directory is the project.
8. (a) Codex with no model and no effort gives the 9 arguments `exec`, `-s`, `workspace-write`, `-C`, `<dir>`, `--json`, `-o`, `<file>`, `<prompt>`, and a model `""` with an effort `"  "` gives the same. (b) A model with no effort gives `-m <model>` and no `-c`; an effort with no model gives `-c model_reasoning_effort=<effort>` and no `-m`.
9. (a) A bare `claude` role gives exactly the 6 arguments `-p`, `--permission-mode`, `auto`, `--output-format`, `json`, `<prompt>`, run in the project. (b) A `claude` role with model `claude-opus-5-5` and effort `high` gives the 10 arguments `-p`, `--permission-mode`, `auto`, `--output-format`, `json`, `--model`, `claude-opus-5-5`, `--effort`, `high`, `<prompt>`.
10. A codex role with phase green gives the same arguments as with phase red, apart from the `-o` file. A claude role with phase red gives the same arguments as with phase green.
11. A prompt holding `'`, `"`, `$HOME`, a backtick, a backslash, blank lines, a leading space and a non-ASCII letter arrives as the last argument, byte for byte, for codex and for claude. No recorded argument equals `resume`, `--resume`, `--continue`, `--last` or `fork`.
12. (a) Agents `gemini` and `Codex`, and `gemini` with a zero timeout too, give `ToolError::Refused` with `by()` `orq`, `what()` `unknown agent <agent>`, and a text of exactly three lines. The empty agent `""` gives what `unknown agent` (`Refusal::new` trims it). Neither fake ran. (b) For codex, the prompts `""`, `resume`, `-x do it` and `--help`, and for claude the prompt `resume`, give `Refused` with what `the prompt cannot be passed to <agent> as an argument`. A zero timeout with a good prompt gives what `session timeout is zero`. No fake ran.
13. A codex program path that does not exist gives `Missing { program: <that path> }`. A directory that does not exist, and a directory that is a file, give `Failed { what: "codex session", .. }` with a detail that holds the path, and the fake never ran.

In `orq-adapter-agent`, reading the output:

14. Under a 30 s timeout, the codex fake prints the live events twice to standard output and twice to standard error (about 120 KB on each, more than a pipe buffer), writes the live last message to `-o`, and exits 0. The result is exit `Some(0)`, not timed out, the final message equal to the fixture, no error, tokens (181037, 154368, 0, 868, 143) and no cost.
15. (a) The live unknown-model events, the live codex stderr and exit 1 give exit `Some(1)`, the error `The 'no-such-model-x' model is not supported when using Codex with a ChatGPT account.`, no final message and zero tokens. (b) Under a 60 s timeout, a fake that prints `codex-failed-no-message.jsonl` (with its empty and `not json` lines) and then ends by its own signal (`/bin/kill -s KILL $$`) gives the error `codex reported turn.failed with no message`, exit `None` and timed out false.
16. (a) The live events with exit 0 give no final message when the fake writes no `-o` file, and none when it writes `blank-line.txt`; the tokens are still read. (b) `codex-timeout-events.jsonl` with exit 0 and no timeout gives an error that starts with `codex output cannot be read`. With the live codex stderr, that error ends with `; stderr: Reading additional input from stdin...`.
17. The live claude GREEN result and exit 0 give exit `Some(0)`, a final message that starts with `The GREEN for item 900 is committed, and its lock is closed.`, no error, tokens (10, 309274, 62569, 1010, 59) and cost `Some(0.5826468)`.
18. (a) The live claude unknown-model result, the live claude stderr and exit 1 give exit `Some(1)`, the error exactly equal to its `result` (no stderr suffix), no final message, zero tokens and cost `Some(0.0)`. (b) An empty stdout with the live claude stderr and exit 1 gives an error that starts with `claude output cannot be read` and ends with `; stderr: [claude-code:unrecognized_model] {"model":"no-such-model-x","query_source":"sdk"}`.

In `orq-adapter-agent`, the process:

19. A codex fake prints the live timeout events, starts `( /bin/sleep 3; printf late > marker ) &` and then runs `/bin/sleep 300`. With a 1 s timeout, `run` returns `Ok` within 15 s, with timed out true, exit `None`, no error, no final message and zero tokens. After `run` returns, neither the recorded `-o` file nor its directory exists. Five seconds after `run` returns, the marker does not exist.
20. A claude fake prints the live GREEN result, starts the same background marker writer, and exits 0. With a 60 s timeout, `run` returns `Ok` with the final message and timed out false. Five seconds after `run` returns, the marker does not exist.
21. For codex and for claude, under a 20 s timeout, the session is not timed out and the stdin record is empty, and the recorded process group equals the recorded pid (both trimmed). (Under nextest the test's own standard input is `/dev/null`, so the open-stdin trap is checked by criterion 23.)
22. `with_environment(&[("PATH", "/usr/bin:/bin"), ("KEEP", "1"), ("MY_SHIPCRAFT_X", "2"), ("shipcraft_lower", "4"), ("SHIPCRAFT_LOCK", "secret-lock-state"), ("SHIPCRAFT_", "3")])`: for codex and for claude, the recorded environment holds the lines `KEEP=1`, `MY_SHIPCRAFT_X=2`, `shipcraft_lower=4` and `PATH=/usr/bin:/bin`. No line starts with `SHIPCRAFT_` or with `CARGO_MANIFEST_DIR=` (which cargo and nextest set on every test process, so its absence shows that nothing of orq's environment was added), and `secret-lock-state` appears nowhere.
23. The inherited environment and an open standard input, the production path. The case is one top-level `#[test]` in `process.rs` (outside any `mod`), whose two halves are chosen by `ORQ_ITEM005_CHILD`.
    - Parent (`ORQ_ITEM005_CHILD` unset): it makes a new case folder holding `bin/codex` (a fake that records into the case's `rec` folder), `rec/` and `project with spaces/`, then reruns its own test binary (`std::env::current_exe()`, with the arguments `--exact <its bare function name> --nocapture`). On that child only, it sets `ORQ_ITEM005_CHILD=1`, `SHIPCRAFT_X=inherited-hook-state`, `ORQ_ITEM005_CASE=<the case folder>` and `PATH=<the case folder>/bin:/usr/bin:/bin` (a replacement, never a prefix of the test's PATH, so a wrong GREEN can never start a real `codex`). It starts the child with `spawn()` and `.stdin(Stdio::piped())`, never with `Command::output()` (which nulls standard input), takes the `ChildStdin` out of the `Child` before `wait_with_output()` (which would close it), and holds it open, writing nothing, until the child has exited. It asserts the child exits 0, then reads the case's `rec` folder, which also proves that the child's test ran (libtest's `--exact` exits 0 when no test matches): `argc` exists, the stdin record is empty, the environment record holds `ORQ_ITEM005_CHILD=1`, no line starts with `SHIPCRAFT_`, and `inherited-hook-state` appears nowhere.
    - Child (`ORQ_ITEM005_CHILD` set): it runs a codex role through `AgentCli::new()`, with no `with_programs` and no `with_environment`, in `<ORQ_ITEM005_CASE>/project with spaces`, under a 20 s timeout, and asserts `run` returns `Ok` with timed out false. It makes no folder of its own.

Expected size: 32 test cases, under the limit of 40, by this budget (cases per criterion). In `orq-core`: 1 for each of 1, 2 and 5, and 2 for each of 3, 4 and 6, which makes 9. Argv and refusals: 1 for each of 7, 10, 11 and 13, and 2 for each of 8, 9 and 12, which makes 10. Output: 1 for each of 14 and 17, and 2 for each of 15, 16 and 18, which makes 8. Process: 1 for each of 19 to 23, which makes 5. A criterion's sub-cases go inside its cases, and its boundary cases go inside its budget, as in item 003; counted by distinct scenarios and fake runs, these 32 cases hold about 70, and the PR says so once. The RED may move a case between criteria but may not go past 36 in all, and it drops no criterion to fit. If it cannot cover a criterion within that, it stops before `shipcraft red` and reports. The split is then decided before a new RED: criteria 14 to 23 (reading the output and controlling the process) move to a follow-up item, and this item keeps 1 to 13.

## Review round 1 (PR #10, two Blocking findings)

The interface is unchanged. Two rules under Behavior were not met, and these criteria pin them.

- **A normal exit near the deadline was marked as a timeout.** The process can exit by itself between orq's last check and the delivery of the timeout's kill, and `timed_out` was then set anyway. The rule is now explicit: `timed_out` is true only when the deadline passed, orq sent the kill, and the process ended by `SIGKILL`. A session that ended with an exit code is never timed out, even when the deadline had passed. A session that ended by another signal is not timed out.
- **A relative `TMPDIR` lost codex's final message.** `std::env::temp_dir()` returns `TMPDIR` as it is, so a relative value gave a relative `-o` path, which codex reads against its own working directory (the request's `dir`), not orq's. The rule "an absolute path" now holds for any `TMPDIR`: a relative temporary directory is read against orq's current directory when the session starts.

24. For claude, a fake that prints the live GREEN result and exits 0 at once, run 30 times under a 1 ns timeout: every result is `Ok`, and no result has both an exit code and timed out true. (On the reviewed code this failed in 28 of 30 runs; the case may run more times to make the failure on that code likely, up to 60.) Every result that is timed out has exit `None`.
25. The relative temporary directory, in a child run of the test binary, like criterion 23 and in the same file, `process.rs`, as one top-level `#[test]` whose halves are chosen by `ORQ_ITEM005_TMP_CHILD`. The parent makes a case folder holding `bin/codex` (a fake that records its `-o` argument, writes `final from fake` to it, and prints the live events), `cwd/tmp/` and `project/`, and reruns its own test binary (`--exact <its bare function name> --nocapture`) with, on the child only, `ORQ_ITEM005_TMP_CHILD=1`, `ORQ_ITEM005_CASE=<the case folder>`, `TMPDIR=tmp` and the child's current directory `<the case folder>/cwd`. The child runs a codex role through `AgentCli::with_programs` with the fake, in `<the case folder>/project`, under a 20 s timeout, and asserts `Ok`, the final message `final from fake`, and a recorded `-o` path that is absolute and starts with the canonical `<the case folder>/cwd/tmp/`. The parent asserts the child exits 0 and that the record exists (so the child's test ran), and that `<the case folder>/cwd/tmp` is empty after the run.

Size: 2 new cases, 34 in all, under the limit of 40 and the cap of 36.
