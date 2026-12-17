# ADR-002 amendment: partial agent profiles

Date: 2026-12-11. Status: approved by the owner on 2026-12-11.

Implementation at main: not implemented; no item implements profiles yet (see Follow-up outside this page).

## Change to the Decision section

Replace the item "An agent is data: command, arguments, account, models and permission mode. Adding an agent is configuration, not code." with the items below. Every other item of the Decision stays as it is.

- An agent has two parts: a family and a profile.
- A family is code in the agent adapter. Today there are two families, codex and claude. A family owns what keeps a session safe and what reads its result.
- A profile is data. It names one family and holds the parts that change between installs and models: the program to run, the extra arguments, extra environment names the session keeps, the model and the effort.
- A profile can add to the family's safety cuts. It can never remove, replace or override one. A profile that tries is refused before any session starts.
- The environment allowlist is one of the family's cuts. A profile may keep an extra name only from a list the family defines in code. That list never holds a login name of another family or a name that weakens a cut. Any other name is refused before the session starts.
- A profile never sets an environment value. A kept name passes orq's own value through, as today.
- A profile never chooses the permission mode or the sandbox. ADR-009 sets the permission mode per autonomy level, so a profile cannot choose it.
- Adding a profile of a known family is configuration, not code.
- Adding a family is code. It is a behavior change and goes through RED and GREEN like any other.
- Agent syntax stays in the agent adapter. The core never learns a flag of any agent (ADR-004).

## What the code does today

Facts at commit f1e1664, all in `crates/orq-adapter-agent/src/lib.rs` unless named otherwise. Line numbers move with later items; the symbol names do not.

- The families are a closed enum: `enum Agent { Codex, Claude }` (`lib.rs:218`). `run_session` maps the role's agent name to it and refuses any other name (`lib.rs:331`, "orq starts only the agents codex and claude").
- The role already carries a model and an effort as data: `Role { agent, model, effort }` (`crates/orq-core/src/lib.rs:236`), read from `.shipcraft.toml` [roles] by `fn role` (`crates/orq-adapter-shipcraft/src/lib.rs:90`). `arguments` turns them into `-m` and `-c model_reasoning_effort=` for codex and `--model` and `--effort` for claude (`lib.rs:717`).
- The program is fixed in code: `AgentCli::new` runs `codex` and `claude` looked up on PATH (`lib.rs:131` and `lib.rs:132`). `AgentCli::with_programs` takes other paths (`lib.rs:143`), but `orq-cli` builds every runner with `AgentCli::new()` (`crates/orq-cli/src/main.rs:946`, `948` and `1433`).
- The permission mode has one variant, `PermissionMode::Auto` (`crates/orq-core/src/lib.rs:751`). `arguments` writes it the same way every time and does not read it: `-s workspace-write` for codex (`lib.rs:737`) and `--permission-mode auto` for claude (`lib.rs:751`, next to `-p` and `--output-format stream-json --verbose` (item 116; `json` before it), whose one `result` line the reader needs).
- The safety cuts are constants: `CODEX_CUTS` (`lib.rs:673`), `CLAUDE_SETTINGS` (`lib.rs:703`) and `CLAUDE_CUTS` (`lib.rs:707`). `CLAUDE_SETTINGS` denies, among others, `git push`, `gh`, `shipcraft pr`, `shipcraft merge`, `shipcraft red`, `orq`, the web tools and the tools that reach other sessions, turns off hooks and claude.ai connectors, and turns on claude's sandbox.
- The environment is an allowlist in code (`lib.rs:1226`, "item 044 choice 7"). When orq passes its own environment, every session keeps `KEPT_NAMES` (`lib.rs:1227`) and `KEPT_PREFIXES` (`lib.rs:1245`). Each family keeps its own login names: `CODEX_LOGIN` (`lib.rs:1247`) and `CLAUDE_LOGIN` (`lib.rs:1249`), chosen in `session_keeps` (`lib.rs:1259`). An environment given with `with_environment` is kept exactly (`lib.rs:176` to `lib.rs:184`). `child_environment` then drops every `SHIPCRAFT_*` name and sets `ORQ_SESSION` (`lib.rs:192` to `lib.rs:194`).
- Codex has a second allowlist, for the model's shell commands: `shell_environment_policy.include_only` inside `CODEX_CUTS` (`lib.rs:683`). It is a different layer, not a copy. It holds TMPPREFIX, which `KEPT_NAMES` does not, and it leaves out `CODEX_LOGIN`, so the account secret never reaches the model's commands.
- Each family has its own temporary folder: `OutputDir` for codex's `-o` file and TMPDIR (`lib.rs:775`), `ClaudeTmp` for `CLAUDE_CODE_TMPDIR` (`lib.rs:819` and `lib.rs:825`).
- Each family has its own result reader: `read_codex` reads JSON lines events and the final message from its `-o` file (`lib.rs:1106`, `lib.rs:529` to `lib.rs:534`), and `read_claude` reads one JSON object (`lib.rs:1168`). `run_session` picks one by family (`lib.rs:528`).
- Each family has its own failure checks: `flag_names` (`lib.rs:1275`) and `rejected_flag` (`lib.rs:1295`) for a flag the agent rejects, and `sandbox_refused` (`lib.rs:1317`) for claude starting without its sandbox.

So the code does not match the replaced item. Model and effort are data. Everything else is code.

## What becomes data

A profile holds:

- the family it belongs to (codex or claude);
- the program, as a name looked up on PATH or a path;
- extra arguments, placed where the family allows them, never after the prompt;
- extra environment names the session keeps, only from the family's list in code, and never their values;
- the model and the effort, as `[roles]` holds them today.

The account stays with the family. Its login names pass orq's own values through, as `CODEX_LOGIN` and `CLAUDE_LOGIN` do today.

## What stays code on purpose

- The safety cuts of each family: `CODEX_CUTS`, `CLAUDE_SETTINGS`, `CLAUDE_CUTS`, the environment allowlist, the `SHIPCRAFT_*` removal, the `ORQ_SESSION` marker and the rule that the prompt is the last argument, or, when a person's text goes with it, all of it goes by standard input and no argument holds any of it (item 145).
- The sandbox and the permission mode. ADR-009 sets the permission mode per autonomy level, so a profile cannot choose it. Each vendor also spells them differently, and a wrong spelling can turn a cut off without an error: codex ignores an unknown `-c` key (`lib.rs:1273` to `lib.rs:1274`). They are tested per family.
- The temporary folders and the environment names the family sets itself (TMPDIR, TMPPREFIX, `CLAUDE_CODE_TMPDIR`). `ClaudeTmp` is under a fixed `/tmp` today (`lib.rs:832`); its place changes with planned item 077 (ADR-011).
- The result reader of each family: how tokens, cost, the session id, the final message and errors are read.
- The checks that turn an agent's refusal into a port failure: a rejected flag and a sandbox that cannot start.

## Why the split

- The safety cuts are the boundaries that ADR-002's Context sets "where they matter". A worker must not push, merge, reach the network or reach other sessions. If a profile could edit them, one line of configuration could undo items 044 to 046. Code keeps them under the locked tests.
- A result reader depends on the output format of one vendor's CLI. A new format needs new parsing and new tests, not a setting.
- The parts that change most often are the program path and the model. The model is safe to change without a test run. A program path to another version of the same CLI is safe only while that version keeps the flags and output format item 004 measured (docs/agents/README.md). A rejected flag is caught at the start (`lib.rs:1295`); a changed output format is not.
- Codex has two allowlists: the process one (`session_keeps`, `lib.rs:1259`) and the commands one (`include_only` in `CODEX_CUTS`, `lib.rs:683`). A profile's extra names reach only the process allowlist. Only family code decides whether a name also goes into `include_only`, and login names never do.

## Adding a profile versus adding a family

- A new profile: write the profile, name it in `[roles]`, run. No RED, no GREEN. Example: a codex binary at another path, a new model of a known family, an extra argument the family allows.
- A new family: a new variant of the family enum, its cuts, its sandbox and permission flags, its temporary folder, its result reader and its failure checks. Each part gets locked tests, measured against the real CLI as item 004 did (docs/agents/README.md). Example: an agent CLI from a third vendor.

## New open questions

- Where does a profile live, and in what format? In `.shipcraft.toml`, in orq's own config, or both? If it lives in `.shipcraft.toml`, orq-adapter-shipcraft reads it, as it reads `[roles]` today.
- How does `[roles]` name a profile, and does a bare `codex` or `claude` stay valid as the default profile of its family?
- How is "a profile can only add" enforced for arguments? Each family must say which extra arguments it accepts, and whether a later `-c` or `--settings` from a profile could win over a cut.
- Which names go on each family's list of extra environment names?
- Should a profile ever choose the account, for example a second claude login with its own `CLAUDE_CONFIG_DIR`? That needs a value, which this amendment does not allow.

## Follow-up outside this page

- No planned item implements profiles yet. An item is needed, after the items that split `lib.rs` (planned items from 088). It changes behavior and goes through RED and GREEN.
- Building an `AgentCli` from a profile is port wiring, so after item 080 it lives in orq-app (ADR-012), not in orq-cli.
- docs/agents/README.md describes the flags of each family. It stays true; the item that adds profiles updates it.
