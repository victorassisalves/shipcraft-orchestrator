# Development documentation

What the orchestrator is, why it is built this way, and what comes next. Read this before working on an item.

This folder is a snapshot taken on 2026-12-05; the roadmap's Shipped lines are as of v0.10.0 (2026-12-08). The planning tool (Hands-off) is the source of truth for decisions and items (ADR-010); when the two differ, Hands-off wins and this folder is updated in a `docs:` PR.

| Path | What it holds |
|---|---|
| `prd.md` | Product requirements: problem, goals G1 to G5, scope |
| `roadmap.md` | Versions 0.1 Pilot, 0.2 Flow, 0.3 Control, and Later, with what each has shipped; (Now) and (Next) are Hands-off priorities |
| `adr/` | Architecture decisions ADR-001 to ADR-010, with the automatic merge amendment to ADR-009 |
| `bdr/` | BDR-001: the rules the product respects whatever the implementation |
| `specs/` | The four specs of version 0.1 (item pipeline, journal and resume, context pack, command line) and spec-05 of version 0.2 (queue, limits and area lock) |
| `items/` | One file per item ready for a RED: discovery card, behavior, frozen interface, countable criteria |
| `escapes/` | Defects that passed review and were found later, each with its reproduction and pre-fix sha, kept as a benchmark |
| `architecture.md` | The blueprint explained (`architecture/blueprint.toml` is enforced by tests) |

## Reading order for a new session

1. `prd.md` and `bdr/bdr-001.md`.
2. `adr/adr-001.md` to `adr-004.md` (pipeline, thin layer, Shipcraft as the gate, ports and adapters).
3. The spec and the item file of the work at hand.

"Open questions" sections were open when the snapshot was taken; check Hands-off before relying on one.
