# Architecture

The blueprint is `architecture/blueprint.toml`. The tests in `crates/orq-arch` read it and every crate manifest, and CI fails when they disagree. This page explains it.

## Layers

| Layer | Crates | May depend on | Holds |
|---|---|---|---|
| core | `orq-core` | nothing | Item state machine, scheduler, ports (traits) and the command interface |
| adapters | `orq-adapter-<port or tool>` | core | The implementation of one outside system's ports (ADR-004) |
| entry | `orq-cli`, later the board and the MCP server | core, adapters | Translation from an outside request to a core command |
| tooling | `orq-arch` | nothing | Build and test helpers |

Dependencies point inward: entry and adapters know the core; the core knows neither.

## Ports

The core reaches the outside world only through ports: version control and hosting, Shipcraft, agent runner, CI, notifications, store, clock and item source. A port is added to the core when the first behavior needs it, not before.

## Rules

- The core has no crates.io dependency unless the blueprint's `external` list names it.
- Every crate is in exactly one layer. A new crate is added to the blueprint in the PR that creates it.
- An entry point adds no behavior. If two entry points would need the same logic, it belongs in the core.
- Sessions the pipeline starts never receive the control interface (command line with write commands, MCP server); enforced for the agent sessions by the agent adapter's argv since item 044.
- State changes only on a durable fact. An agent's message is not a fact.

## Changing the blueprint

A change to `architecture/blueprint.toml` is an architecture decision. The PR says which decision record covers it. Decision records are in `docs/adr/`; the planning tool is their source of truth (`docs/README.md`).
