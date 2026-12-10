# Escapes: defects that passed review

This folder records defects that got past orq's RED, GREEN and review and were found later by a probe (a session that runs adversarial cases against a PR's head). Each record keeps the reproduction, as a self-contained script with fake tools only; the sha where the defect still reproduced before its fix (the pre-fix sha); the rule it breaks; its root cause; and the item that fixed it.

Why: each fix can later be reverted on a copy of the repository. The pre-fix sha and the reproduction then give a benchmark of real defects, and a new review or test method can be scored on whether it catches them. So a record keeps its reproduction and its pre-fix sha after the fix lands.

A record is `<escape id>.md`. The id is `pr<PR number>-<probe sha, 12 hex>-F<finding>`. When two findings are one defect, one record holds both and the table names both.

Severity is one of crash, data_or_access, wrong_result or message. Release is the first release that shipped the defect, the tag the fixing item's `Fixes release:` line names.

| Escape | Pre-fix sha | Probe sha | PR final sha | Severity | Release | Fixed by |
|---|---|---|---|---|---|---|
| [pr8-ce87472bf484-F3](pr8-ce87472bf484-F3.md), with pr8-65711026657a-F2: a file named as the project gives ".shipcraft.toml failed" | a39c229a5727 | ce87472bf484, 65711026657a | 519d5208829d | message | shipcraft-orchestrator-v0.1.0 | item 056 |
| [pr13-b858b2475231-F1](pr13-b858b2475231-F1.md): after SIGTERM with a blocked stderr, orq commits the RED and starts the next step | a39c229a5727 | b858b2475231 | 68d253878771 | wrong_result | shipcraft-orchestrator-v0.1.0 | item 055 |
