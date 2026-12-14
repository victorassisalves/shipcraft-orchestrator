# Roadmap

Priority in Hands-off is the version an idea sits in. Target dates are proposals. The (Now) and (Next) labels are Hands-off priorities, not release status; the Shipped lines say what is released; `CHANGELOG.md` lists every release.

## Version 0.1 "Pilot" (Now), target 2026-12-19

One project, one item end to end.

### Idea: Rework baseline before the pilot
Goal: G2. Run `shipcraft report` and `shipcraft report --findings` on two projects and record review rounds, redos and the three most frequent finding classes.
- Run both reports on Shipcraft and on one private project
- Record rounds per item, redos per lock and lead time
- Name the three top finding classes
- Replace the simulator's assumed rates with the measured ones

### Idea: Walking skeleton, one item through the pipeline
Goal: G1, G4. A command takes one item of one project from spec to merge: worktree, phase sessions started with the roles of `.shipcraft.toml`, progress only on facts.
- Item state machine: spec, red, green, pr, ci, review, merge
- Worktree and branch per item
- Start a headless agent session per phase with the role's agent, model and effort
- Read facts from git and from `shipcraft status`
- Stop and report on any Shipcraft refusal, verbatim

### Idea: Attempt journal with crash and resume
Goal: G4. Every attempt is recorded outside git. Killing the orchestrator between RED and GREEN and starting it again resumes the item without skipping RED and without breaking the lock.
- Local store for attempts: phase, session, start, end, result, tokens
- Lock per worktree
- Resume from recorded facts
- Acceptance test: kill between RED and GREEN, restart, item finishes
- Acceptance test: resume with a different vendor for the next phase

### Idea: Context pack per phase
Goal: G4, G2. Each session receives the minimum it needs, in a fixed order: stable project rules first, item files last.
- Item folder: spec, frozen interface, tests and lock, CI log, review notes, journal
- Pack per phase: RED never sees GREEN code
- Stable prefix first, so the prompt cache is reused
- Record the pack version in each attempt

### Idea: Reactions to PR, CI and review with a round cap
Goal: G1. CI failure and Blocking review findings go back to the branch owner automatically, up to a cap. Past the cap the item stops and asks for Victor.
- CI failure returns the log to a fix session
- Blocking finding returns the notes to a fix session
- CI and review run in parallel, tied to the commit SHA
- Round caps configurable; past the cap, stop and notify
- Independent timer for a PR with no activity

### Idea: Numbers per item
Goal: G1, G2, G5. Human minutes, rounds per phase, tokens and estimated cost per item, from the first pilot item.
- Human minutes per item: waits outside shipmaster measured (item 054); effort stays not measured
- Rounds of RED, CI and review per item, with the reason of each return
- Tokens and estimated cost per phase
- One text and one JSON report

## Version 0.2 "Flow" (Next), target 2027-01-16

Shipped from v0.3.0 to v0.10.0 (see `CHANGELOG.md`): the queue, its limits, the area and item locks, the stale-base gate, signals and restart, and the status view. How to run it: `README.md`, section Queue. Still open: the RED coverage check of the discovery card, the inbox and the board.

### Idea: Queue with Now, Next and Later
The pipeline pulls from Now, top to bottom. Queue size is separate from the work-in-progress limit.
- Shipped: the planner (item 022, v0.3.0), the queue file (item 024, v0.4.0) and `shipmaster queue <file> [--once]` (item 030, v0.7.0)

### Idea: Limits per project and overall
Work-in-progress limit per project (default 2) and overall, local agent session limit, runner slots shared across projects.
- Shipped: the limits in the queue file (item 024, v0.4.0); session and runner slots for `shipmaster run --queue` (items 025 and 026, v0.5.0); the planner and the queue loop hold the work-in-progress limits (item 022, v0.3.0; item 030, v0.7.0)

### Idea: Area lock
Two items in the same area of the same project do not run together.
- Shipped: the `Area:` line (item 023, v0.4.0); the areas frozen in the item lock (item 027, v0.6.0), read from the worktree's start commit (item 035, v0.8.0); the planner and the queue loop keep two items of one area apart (item 022, v0.3.0; item 030, v0.7.0)

### Idea: Item lock
A second `shipmaster run --queue` of an item that already runs is refused, whether the queue or a person started it.
- Shipped: `<file>.orq/items/<project>-<id>.lock` (item 027, v0.6.0), with fixes (item 035, v0.8.0)

### Idea: Stale-base gate
No fresh item starts on a `main` that is behind `origin/main`.
- Shipped: `shipmaster queue` fetches `origin`'s `main` before a fresh start (item 031, v0.9.0)

### Idea: Signals, crash and restart
Stopping the queue leaves its children running, and a new queue does not start them twice.
- Shipped: `keeps running` lines and exit 128 + n (item 032, v0.10.0)

### Idea: Status view
One read-only view of what runs, what waits and why.
- Shipped: `shipmaster status <file> [--json]` (item 028, v0.6.0)

### Idea: Discovery card as the gate to Now
An item enters Now only with problem, countable acceptance criteria and a success signal. The RED must cover each criterion.
- Shipped: the gate, opt-in per project with card_gate = true (item 052, v0.28.0)
- Open: the check that the RED covers each criterion

### Idea: Inbox of what needs Victor
Only what code and the product manager role could not solve, each with the evidence needed to decide, plus notifications.
- Shipped: `shipmaster pending <file> [--json]` (items 053 and 066)
- Shipped: `shipmaster answer <file> <id> retry|hold` (item 069)
- Shipped: `shipmaster queue` runs `--notify` with `pending <id>` for each new wait (item 070)
- Open: answers to an item file's open decisions

### Idea: Read-only local board
One card per item with RED and GREEN inside it, lanes per project, position derived from facts.
- Open

## Version 0.3 "Control" (Next), target 2027-02-13

### Idea: MCP server over the same commands
Tools to add an item, read status, list and answer pending decisions. Worker sessions never receive this server.

### Idea: Autonomy levels
Assisted, Supervised and Autonomous, with a permission ceiling per level. Merge approval never expires.

### Idea: Rework screen and findings loop
Per item, rounds and reasons. Per week, the recurring finding classes with a proposed test, lint or review rule, and the count before and after.

### Idea: Product manager role called by event
Proposes slicing, order and triage. Code moves the cards. Memory in versioned files.

### Idea: Interface in Portuguese and English
No fixed text in screens; message catalogs per language; a lint rule refuses fixed text in components.

## Later (no version)

- Second team as the default, with fairness across projects
- Release train with rollback facts
- Scheduled cleanup items for stale docs and architecture drift
- Evaluation set of 20 to 50 delivered items for models, briefs and skills
- Remote access with authentication
- Hands-off as a source of tasks
- STUDY-001: a database (SQLite) for the state, a study with no code and not a queue item. It measures build cost and binary size on the three operating systems, WAL on WSL and synced folders, concurrent run writers, all-or-nothing writes, migration from the journal, agents that grep the state, and restore. It starts when the history reaches tens of thousands of lines, several facts must be written all-or-nothing, or the state is shared across machines (ADR-017)
