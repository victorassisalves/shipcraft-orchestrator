# ADR-009 amendment: automatic merge as a per-project setting

Date: 2026-12-05. Status: approved by the owner on 2026-12-05.

Implementation at main: not implemented; orq never merges (spec-04's write set).

## Change to the Decision section

Replace the item "At the Assisted level, merge waits for Victor's click and never expires into approval." with the items below. Every other item of the Decision stays as it is.

- Automatic merge is a per-project setting. Victor turns it on or off. It is off in a new project.
- With the setting off, merge waits for Victor's click and never expires into approval.
- With the setting on, the orchestrator merges without a click only when all of these facts exist for the same commit: CI is green, the cross review approved it (reviewer from a different model family than the author), and the locked tests pass.
- The slice must be inside the project's size limit. A larger slice waits for a click.
- Automatic merge uses squash, so one revert undoes the whole item.
- Release, dependency changes and security-sensitive changes always wait for a person, whatever the setting.
- A global pause switch stops every automatic merge at once.
- The autonomy level decides whether the setting may be turned on: never at Assisted, allowed at Supervised and Autonomous.
- The orchestrator records the revert rate and the post-merge failure rate of automatic merges. If either rises above the project's threshold, the project goes back to manual merge and Victor is told.
- Merge stays a typed action of the orchestrator. A worker session never merges.

## New section: Why automatic merge is allowed

Anthropic reported in March 2026 that users accept 93% of permission prompts. A click given by habit adds waiting time and little protection. The protection comes from the facts checked before the merge and from a cheap way back (squash and revert), so the click becomes optional where those facts exist.

## New open questions

- What is the threshold of reverts and post-merge failures that sends a project back to manual merge?
- Which paths count as security-sensitive in each project?
- Does the size limit for automatic merge equal the slice limit of the process profile, or is it smaller?

## Follow-up outside this page

BDR-001 rule HR-1 ("Merge and release are approved by a person at the Assisted level") stays true. A rule for the automatic merge conditions can be added to BDR-001 after this amendment is approved.
