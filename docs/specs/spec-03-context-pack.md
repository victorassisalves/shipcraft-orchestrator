# Spec: context pack per phase (0.1)

Tags: spec, v0.1

## Behavior

- Each item has a folder with: spec, frozen interface, tests and lock reference, CI log, review notes, diary.
- A pack is built for each phase from those files.
- Order: project rules, blueprint and the phase brief first; item files last.
- RED receives the discovery card, the spec, the frozen interface and the existing tests of the area. It never receives GREEN code.
- GREEN receives the spec, the frozen interface, the locked tests and the diary.
- Review receives the spec, the diff, the CI log and the notes of earlier rounds.
- A fix session receives what GREEN received plus the failing log or the Blocking notes.
- The pack records the version of each guide and brief it used.
- No secret value enters a pack.

## Acceptance criteria

- The RED pack of an item in repair contains the GREEN report and none of the GREEN code.
- Two packs of the same phase for the same item share an identical prefix.
- An attempt row names the pack version and guide versions.
- A pack built from a project with environment variables contains their names only.
