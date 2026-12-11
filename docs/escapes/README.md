# Escapes: defects that passed review

This folder records defects that got past orq's RED, GREEN and review and were found later by a probe (a session that runs adversarial cases against a PR's head). Each record keeps the reproduction, as a self-contained script with fake tools only; the sha where the defect still reproduced before its fix (the pre-fix sha); the rule it breaks; its root cause; and the item that fixed it.

Why: each fix can later be reverted on a copy of the repository. The pre-fix sha and the reproduction then give a benchmark of real defects, and a new review or test method can be scored on whether it catches them. So a record keeps its reproduction and its pre-fix sha after the fix lands.

A record is `<escape id>.md`. The id is `pr<PR number>-<probe sha, 12 hex>-F<finding>`. When two findings are one defect, one record holds both and the table names both. A defect found by a POC run on main has the id `<defect key>-poc<POC number>`; its Probe sha is the main the POC ran on, and its PR final sha is `none (found on main)`. A defect found by an audit of main while an item was drafted has the id `A<n>-item<NNN>`, with `<NNN>` that item's number and `<n>` the record's number among that audit's records; its Probe sha is the main the audit read, and its PR final sha is `none (found on main)`.

Severity is one of crash, data_or_access, wrong_result or message. Release is the first release that shipped the defect, the tag the fixing item's `Fixes release:` line names.

| Escape | Pre-fix sha | Probe sha | PR final sha | Severity | Release | Fixed by |
|---|---|---|---|---|---|---|
| [pr8-ce87472bf484-F3](pr8-ce87472bf484-F3.md), with pr8-65711026657a-F2: a file named as the project gives ".shipcraft.toml failed" | a39c229a5727 | ce87472bf484, 65711026657a | 519d5208829d | message | shipcraft-orchestrator-v0.1.0 | item 056 |
| [pr13-b858b2475231-F1](pr13-b858b2475231-F1.md): after SIGTERM with a blocked stderr, orq commits the RED and starts the next step | a39c229a5727 | b858b2475231 | 68d253878771 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 055 |
| [D10-poc057](D10-poc057.md): a closed stderr or stdout makes orq panic and exit 101 | 0cc585e78760 | 4e6f01e7d4ec (POC-057 B1, on main) | none (found on main) | crash | shipcraft-orchestrator-v0.1.0 | item 063 |
| [pr8-65711026657a-F1](pr8-65711026657a-F1.md): a non-UTF-8 argument makes orq panic (exit 101) | a39c229a5727 | 65711026657a | 519d5208829d | crash | shipcraft-orchestrator-v0.1.0 | item 057 |
| [pr27-f74be279a81f-F1](pr27-f74be279a81f-F1.md): the replay cap refusal's count is clamped to the run's cap | a39c229a5727 | f74be279a81f | f77bb62c33d6 | message | shipcraft-orchestrator-v0.2.0 | item 062 |
| [pr46-fc32c57b9eae-F1](pr46-fc32c57b9eae-F1.md): the base fetch moves `main` through a symlinked `refs/remotes/origin` | a39c229a5727 | fc32c57b9eae | 7c763b1a5d15 | data_or_access | shipcraft-orchestrator-v0.9.0 | item 061 |
| [D7-poc057](D7-poc057.md): orq status ignores held item locks that orq queue counts | dfec887cc975 | 4e6f01e7d4ec (POC-057 B1, on main) | none (found on main) | wrong_result | shipcraft-orchestrator-v0.6.0 | item 064 |
| [pr10-ab0a0a741908-F1](pr10-ab0a0a741908-F1.md): a relative agent program path, or a relative or empty PATH entry, resolves in the session worktree | a39c229a5727 | ab0a0a741908 | 01a8b160f439 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 058 |
| [pr10-ab0a0a741908-F3](pr10-ab0a0a741908-F3.md): an agent program with a missing #! interpreter is reported as "not installed" | a39c229a5727 | ab0a0a741908 | 01a8b160f439 | message | shipcraft-orchestrator-v0.1.0 | item 058 |
| [pr24-8caf67c1f4fc-F1](pr24-8caf67c1f4fc-F1.md): a symlinked `<project>.orq` breaks orq's recognition of its own worktree | a39c229a5727 | 8caf67c1f4fc | 20f5f504cb46 | wrong_result | shipcraft-orchestrator-v0.2.0 | item 060 |
| [pr11-c269bad37561-F1](pr11-c269bad37561-F1.md): a failing post-checkout hook leaves the item branch behind a before-the-branch refusal | a39c229a5727 | c269bad37561 | 99b5ed6de3f2 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 059 |
| [A1-item067](A1-item067.md): `orq run` takes its run lock through a symlinked `run.lock` and empties the file it points to | 798a231c513b | 765ffd7fb832 (item 067's audit, on main) | none (found on main) | data_or_access | shipcraft-orchestrator-v0.2.0 | item 068 |
| [A2-item067](A2-item067.md): `orq run` opens its journal through a symlinked `journal.jsonl` and creates the file outside the git dir | 798a231c513b | 765ffd7fb832 (item 067's audit, on main) | none (found on main) | data_or_access | shipcraft-orchestrator-v0.2.0 | item 068 |
