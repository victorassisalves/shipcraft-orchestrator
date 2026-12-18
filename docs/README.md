# Development documentation

What Shipmaster (the `shipmaster` command) is, why it is built this way, and what comes next. Read this before working on an item.

This folder was first taken from the planning tool on 2026-12-05 and is updated in `docs:` PRs since; the roadmap's Shipped lines name the release of each item they list, and `CHANGELOG.md` lists every release. The planning tool (Hands-off) is the source of truth for decisions and items (ADR-010); when the two differ, Hands-off wins and this folder is updated in a `docs:` PR.

| Path | What it holds |
|---|---|
| `prd.md` | Product requirements: problem, goals G1 to G5, scope |
| `roadmap.md` | Versions 0.1 Pilot, 0.2 Flow, 0.3 Control, and Later, with what each has shipped; (Now) and (Next) are Hands-off priorities |
| `adr/` | Architecture decisions and their amendments, listed below |
| `bdr/bdr-001.md` | BDR-001: the rules the product respects whatever the implementation |
| `specs/` | The specs, listed below |
| `items/` | The items index: one file per item, `item-<id>-<name>.md`, ready for a RED: discovery card, behavior, frozen interface, countable criteria. Ids have gaps; a planned item gets its file here before its RED |
| `escapes/` | Defects that passed review and were found later, each with its reproduction and pre-fix sha, kept as a benchmark; `escapes/README.md` lists them |
| `agents/` | How the agents run headless (item 004, the real-agent gate), with sample outputs |
| `baseline/` | The rework baseline measured before the pilot (2026-12) |
| `architecture.md` | The blueprint explained (`architecture/blueprint.toml` is enforced by tests) |

### Decisions

| File | Decision |
|---|---|
| `adr/adr-001.md` | Deterministic pipeline: code owns the queue and the state, a model is called only for judgement |
| `adr/adr-002.md` | A thin layer over the agent CLIs: headless sessions, a fresh one per phase |
| `adr/adr-002-amendment-agent-profiles.md` | Amendment: an agent is a family in code plus a profile as data that can only add safety cuts |
| `adr/adr-003.md` | Shipcraft is the only gate and the single source of roles |
| `adr/adr-003-amendment-delivered-scope.md` | Amendment: the Shipcraft files shipmaster reads for fix rounds (item 015), approved |
| `adr/adr-004.md` | Ports and adapters, with one command interface, and a blueprint enforced by tests |
| `adr/adr-004-amendment-arch-guardrails.md` | Amendment: what `orq-arch` checks: no dependency inside a layer, no I/O in the core, tests in `tests/` (item 074) |
| `adr/adr-005.md` | Rust as the implementation language |
| `adr/adr-006.md` | Its own repository, using Shipcraft from the first commit |
| `adr/adr-007.md` | Item context in files, attempts in a local journal |
| `adr/adr-008.md` | Code in English, interface texts in catalogs per language |
| `adr/adr-009.md` | Permissions, and actions that cannot be undone stay outside worker sessions |
| `adr/adr-009-amendment-auto-merge.md` | Amendment: automatic merge as a per-project setting |
| `adr/adr-009-amendment-red-main-stops.md` | Amendment: automatic merge of parallel items, and a red `main` stops the line |
| `adr/adr-010.md` | What runs inside the orchestrator and what stays outside (Hands-off) |
| `adr/adr-011.md` | Platform support: macOS and Linux, Windows through WSL, native Windows in stages |
| `adr/adr-011-amendment-support-layer.md` | Amendment: the support layer crate `orq-platform`, its two items (077 and 091) and its Windows answers |
| `adr/adr-011-amendment-command-runner.md` | Amendment: one command runner for git, gh and shipcraft, its deadlines and the `command_deadline` code |
| `adr/adr-012.md` | An application layer crate, `orq-app`, between the entry points and the core |
| `adr/adr-012-amendment-json-errors.md` | Amendment: the `orq-error` and `orq-answer` documents land before `orq-app` (item 082) |
| `adr/adr-012-amendment-json-snapshots.md` | Amendment: the snapshot test of the five JSON documents lands before `orq-app`, and item 080 keeps it passing (item 085) |
| `adr/adr-012-amendment-orq-app.md` | Amendment: `orq-app` lands in four items, with the blueprint in two steps (items 080, 093, 094, 095 and 097) |
| `adr/adr-012-amendment-cancel.md` | Amendment: the run's cancel token lives in the support layer, and `main` returns every exit code (item 081) |
| `adr/adr-013.md` | The ready card: what an item file needs before its RED, and the item commands |
| `adr/adr-014.md` | The mission pm: the mission as the unit of autonomy, enforced by shipmaster |
| `adr/adr-015.md` | Fresh items start from the fetched `origin/main`, not the local `main` |
| `adr/adr-016.md` | The product is named Shipmaster; the command is `shipmaster` (item 123), and the rest of the rename is planned, not approved |

Each ADR's Status line also says how much of it main implements.

### Specs

| File | What it specifies |
|---|---|
| `specs/spec-01-item-pipeline.md` | The item pipeline (0.1) |
| `specs/spec-02-journal-resume.md` | The attempt journal and resume (0.1) |
| `specs/spec-03-context-pack.md` | The context pack per phase (0.1) |
| `specs/spec-04-cli.md` | The command line: commands, lines, exit codes, JSON documents and the write set (0.1) |
| `specs/spec-05-queue-and-limits.md` | The queue, its limits and the area lock (0.2) |
| `specs/spec-06-environment-contract.md` | The environment contract: what shipmaster promises in a hostile but legal environment (0.2) |

## Reading order for a new session

1. `prd.md` and `bdr/bdr-001.md`.
2. `adr/adr-001.md` to `adr-004.md` (pipeline, thin layer, Shipcraft as the gate, ports and adapters).
3. The spec and the item file of the work at hand.

"Open questions" sections were open when each page was written; check Hands-off before relying on one.
