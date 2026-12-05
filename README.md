# Shipcraft Orchestrator

Takes a ready item to merge through the [Shipcraft](https://github.com/victorassisalves/shipcraft) flow: spec, RED, GREEN, PR, CI, review and merge. Code owns the queue and the state; a model is called only for judgement.

Status: version 0, nothing usable yet. This repository holds the workspace skeleton.

## Principles

- **A deterministic pipeline.** State comes from durable facts (git, Shipcraft, CI, review), never from an agent's own account of its work.
- **A thin layer over the agent CLIs.** The orchestrator starts headless sessions of existing agents; it has no agent loop of its own.
- **Shipcraft is the only gate.** The orchestrator talks to it through its command line and never edits locks, hooks or config.
- **Ports and adapters.** One core, one command interface; the command line, the board and the MCP server are thin adapters.

## Layout

| Path | What it is |
|---|---|
| `crates/orq-core` | Item state machine, scheduler and ports. No git hosting, agents or interface. |
| `crates/orq-cli` | The `orq` command line, a thin adapter over the core. |
| `crates/orq-arch` | Architecture tests that enforce the blueprint. |
| `architecture/blueprint.toml` | Layers, their crates and what each may depend on. |
| `docs/architecture.md` | The blueprint explained, and how to change it. |

`orq` is a working name for the command.

## Develop

Requirements: the Rust toolchain pinned in `rust-toolchain.toml`, [cargo-nextest](https://nexte.st) and [Shipcraft](https://github.com/victorassisalves/shipcraft).

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
```

This repository uses Shipcraft: a behavior change starts with a failing test and `shipcraft red`. See `AGENTS.md`.

## Process

- Trunk-based: short branches, squash merge to `main`.
- [Conventional Commits](https://www.conventionalcommits.org) in commits and PR titles.
- [Semantic Versioning](https://semver.org), with releases opened by release-please. The version lives in `version.txt`.
- Code, comments, commits and command line output are in English. Interface texts live in catalogs per language.
