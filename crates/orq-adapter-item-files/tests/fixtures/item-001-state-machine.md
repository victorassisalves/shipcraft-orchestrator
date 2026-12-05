# Item 001: item state machine, the straight path (0.1 Pilot)

Status: proposal by Claude for the first RED. From the spec "item pipeline (0.1)" and ADR-001.

## Discovery card

- Problem: nothing owns the state of an item today; an agent's message is taken as progress.
- Success signal: every state change in the pilot is explained by one recorded fact.
- Out of this item: CI and review rounds, SHA matching and round caps (item 002); the journal; any I/O.

## Behavior

- States: queued, spec, red, green, pr, ci, review, merge, done.
- A behavior item walks: queued, spec, red, green, pr, ci, review, merge, done.
- A mechanical item walks: queued, green, pr, ci, review, merge, done (no spec, no red).
- A state changes only when the fact of the current step arrives:
  - queued: item started
  - spec: spec ready
  - red: RED commit with the lock
  - green: GREEN commit with the lock closed
  - pr: PR opened
  - ci: checks green at the PR head
  - review: review approved
  - merge: merge commit
- A fact that is not the one the current state waits for changes nothing and is reported as ignored (this covers a repeated event and an event out of order).
- The function is pure: no clock, no I/O, same input gives the same output.

## Frozen interface (crate `orq-core`)

```rust
pub enum Lane { Behavior, Mechanical }

pub enum State { Queued, Spec, Red, Green, Pr, Ci, Review, Merge, Done }

pub enum Fact {
    Started,
    SpecReady,
    RedCommitted,      // RED commit with the lock
    GreenCommitted,    // GREEN commit with the lock closed
    PrOpened,
    CiPassed,
    ReviewApproved,
    Merged,
}

pub enum Outcome {
    Moved { from: State, to: State },
    Ignored { state: State },
}

pub struct Item { /* private fields */ }

impl Item {
    pub fn new(lane: Lane) -> Item;          // starts in State::Queued
    pub fn lane(&self) -> Lane;
    pub fn state(&self) -> State;
    pub fn apply(&mut self, fact: Fact) -> Outcome;
}
```

All four enums derive `Debug, Clone, Copy, PartialEq, Eq`. Tests live in `crates/orq-core/tests/`.

## Acceptance criteria (countable)

1. A behavior item given the 8 facts in order ends in `Done`, with 8 `Moved` outcomes naming each pair.
2. A mechanical item given `Started, GreenCommitted, PrOpened, CiPassed, ReviewApproved, Merged` ends in `Done`.
3. A mechanical item never enters `Spec` or `Red`: `SpecReady` and `RedCommitted` are ignored in every state.
4. For every state and every fact other than the expected one, the state is unchanged and the outcome is `Ignored` (table test over all pairs, both lanes).
5. The same fact applied twice moves once.
6. `Done` ignores every fact.

Expected size: about 10 to 15 test cases, under the limit of 40.
