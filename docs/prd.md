# Shipcraft Orchestrator

## Problem

Victor develops through Claude Code and follows the Shipcraft flow by hand: he starts each phase, writes each prompt, watches each PR, CI run and review, and carries the context of every item in his head and in the chat. Work stalls when he is away, context is lost between phases, and nothing shows where rework comes from.

## Who it is for

- Victor, running several private projects and Shipcraft itself.
- Later, any Shipcraft user who wants the same flow. Their process stays their own: nothing here imposes Victor's profile on them.

## What it is

A thin layer over the agent CLIs (Claude Code, Codex). It owns the queue, the state of each item, the context handed to each phase, the gates and the numbers. The agent loop, the tools and context compaction stay with the agent CLI.

## What it is not

- Not a swarm. One or two teams at a time, where a team is one item with its RED, GREEN and review sessions.
- Not a replacement for Shipcraft. Shipcraft guarantees; the orchestrator prevents and organizes.
- Not a new agent or a new model harness.
- Not a deploy tool. It records release facts; the deploy stays in the tool already in use.

## Goals

- G1. Less of Victor's time per item: human minutes per item, measured from the first pilot item.
- G2. Less rework: RED redos, CI rounds and review rounds per item below the baseline taken before the pilot.
- G3. Shorter lead time from start of work to main, without a higher change failure rate.
- G4. No lost context: every phase starts from files of the item, never from a chat.
- G5. Known cost: tokens and estimated cost per item and per phase.

## Principles

- Deterministic code owns queue, concurrency, retries and state. A model is called for judgement only.
- State is derived from durable facts (git, Shipcraft, CI, review), never from what an agent says it did.
- Whoever writes does not evaluate, and whoever evaluates does not approve.
- A rule that must always hold is code (hook, lint, architecture test, Shipcraft gate). A skill teaches; it does not guarantee.
- Every layer and every rule ships with the number that justifies it and the condition that removes it.
- Small first: one project, one item end to end, before anything else.

## Scope by version

- 0.1 Pilot: one project, one item from spec to main through the command line, with an attempt journal, crash and resume, and per-item numbers.
- 0.2 Flow: queue with Now, Next and Later, limits per project and overall, area lock, runner slots, an inbox of what needs Victor, and a read-only local board.
- 0.3 Control: MCP server, autonomy levels, rework screen with the findings loop, product manager role called by event, interface in Portuguese and English.
- Later: second team as default, release train, scheduled cleanup, evaluation set, remote access, Hands-off as a source of tasks.

## Risks

- Building structure the models no longer need. Mitigation: each layer has a metric and is re-tested at every model release.
- The orchestrator hides Shipcraft refusals instead of surfacing them. Mitigation: refusals are shown verbatim and counted.
- Two items touching the same code. Mitigation: area lock, and one spec file per item in Shipcraft.
- Approval fatigue. Mitigation: only what code and the product manager role could not solve reaches Victor.
