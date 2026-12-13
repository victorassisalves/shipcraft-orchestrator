use shipmaster_core::{Fact, Item, Lane, Outcome, State};

const ALL_FACTS: [Fact; 8] = [
    Fact::Started,
    Fact::SpecReady,
    Fact::RedCommitted,
    Fact::GreenCommitted,
    Fact::PrOpened,
    Fact::CiPassed,
    Fact::ReviewApproved,
    Fact::Merged,
];

const BEHAVIOR_PATH: [(State, Fact, State); 8] = [
    (State::Queued, Fact::Started, State::Spec),
    (State::Spec, Fact::SpecReady, State::Red),
    (State::Red, Fact::RedCommitted, State::Green),
    (State::Green, Fact::GreenCommitted, State::Pr),
    (State::Pr, Fact::PrOpened, State::Ci),
    (State::Ci, Fact::CiPassed, State::Review),
    (State::Review, Fact::ReviewApproved, State::Merge),
    (State::Merge, Fact::Merged, State::Done),
];

const MECHANICAL_PATH: [(State, Fact, State); 6] = [
    (State::Queued, Fact::Started, State::Green),
    (State::Green, Fact::GreenCommitted, State::Pr),
    (State::Pr, Fact::PrOpened, State::Ci),
    (State::Ci, Fact::CiPassed, State::Review),
    (State::Review, Fact::ReviewApproved, State::Merge),
    (State::Merge, Fact::Merged, State::Done),
];

fn path(lane: Lane) -> &'static [(State, Fact, State)] {
    match lane {
        Lane::Behavior => &BEHAVIOR_PATH,
        Lane::Mechanical => &MECHANICAL_PATH,
    }
}

// Reach states only through the public constructor and recorded facts.
fn after_steps(lane: Lane, count: usize) -> Item {
    let mut item = Item::new(lane);
    for &(from, fact, to) in &path(lane)[..count] {
        assert_eq!(item.state(), from);
        assert_eq!(item.apply(fact), Outcome::Moved { from, to });
        assert_eq!(item.state(), to);
        assert_eq!(item.lane(), lane);
    }
    item
}

#[test]
fn behavior_item_starts_queued_in_its_lane() {
    let item = Item::new(Lane::Behavior);
    assert_eq!(item.lane(), Lane::Behavior);
    assert_eq!(item.state(), State::Queued);
}

#[test]
fn mechanical_item_starts_queued_in_its_lane() {
    let item = Item::new(Lane::Mechanical);
    assert_eq!(item.lane(), Lane::Mechanical);
    assert_eq!(item.state(), State::Queued);
}

#[test]
fn behavior_item_moves_through_all_eight_steps_to_done() {
    let item = after_steps(Lane::Behavior, BEHAVIOR_PATH.len());
    assert_eq!(item.state(), State::Done);
}

#[test]
fn mechanical_item_moves_through_six_steps_to_done() {
    let item = after_steps(Lane::Mechanical, MECHANICAL_PATH.len());
    assert_eq!(item.state(), State::Done);
}

#[test]
fn mechanical_item_ignores_spec_and_red_facts_at_every_reachable_state() {
    for count in 0..=MECHANICAL_PATH.len() {
        for fact in [Fact::SpecReady, Fact::RedCommitted] {
            let mut item = after_steps(Lane::Mechanical, count);
            let state = item.state();
            assert!(!matches!(state, State::Spec | State::Red));
            assert_eq!(item.apply(fact), Outcome::Ignored { state });
            assert_eq!(item.state(), state);
            assert_eq!(item.lane(), Lane::Mechanical);
        }
    }
}

fn assert_unexpected_facts_are_ignored(lane: Lane) {
    let steps = path(lane);
    for count in 0..=steps.len() {
        let expected_fact = steps.get(count).map(|&(_, fact, _)| fact);
        let state = steps.get(count).map_or(State::Done, |&(from, _, _)| from);
        for fact in ALL_FACTS {
            if Some(fact) == expected_fact {
                continue;
            }
            let mut item = after_steps(lane, count);
            assert_eq!(item.state(), state);
            assert_eq!(
                item.apply(fact),
                Outcome::Ignored { state },
                "lane {lane:?}, state {state:?}, unexpected fact {fact:?}"
            );
            assert_eq!(item.state(), state);
            assert_eq!(item.lane(), lane);
            // Ignoring a fact must not prevent the expected fact from moving next.
            if let Some(&(_, expected, to)) = steps.get(count) {
                assert_eq!(item.apply(expected), Outcome::Moved { from: state, to });
                assert_eq!(item.state(), to);
            }
        }
    }
}

#[test]
fn behavior_item_ignores_every_unexpected_state_fact_pair() {
    assert_unexpected_facts_are_ignored(Lane::Behavior);
}

#[test]
fn mechanical_item_ignores_every_unexpected_state_fact_pair() {
    assert_unexpected_facts_are_ignored(Lane::Mechanical);
}

fn assert_repeated_facts_move_once(lane: Lane) {
    let mut item = Item::new(lane);
    for &(from, fact, to) in path(lane) {
        assert_eq!(item.apply(fact), Outcome::Moved { from, to });
        assert_eq!(item.state(), to);
        assert_eq!(item.apply(fact), Outcome::Ignored { state: to });
        assert_eq!(item.state(), to);
        assert_eq!(item.lane(), lane);
    }
    assert_eq!(item.state(), State::Done);
}

#[test]
fn behavior_item_moves_once_when_each_fact_is_applied_twice() {
    assert_repeated_facts_move_once(Lane::Behavior);
}

#[test]
fn mechanical_item_moves_once_when_each_fact_is_applied_twice() {
    assert_repeated_facts_move_once(Lane::Mechanical);
}

fn assert_done_ignores_every_fact(lane: Lane) {
    let mut item = after_steps(lane, path(lane).len());
    for fact in ALL_FACTS.into_iter().cycle().take(ALL_FACTS.len() * 2) {
        assert_eq!(
            item.apply(fact),
            Outcome::Ignored { state: State::Done },
            "lane {lane:?}, fact {fact:?} after Done"
        );
        assert_eq!(item.state(), State::Done);
        assert_eq!(item.lane(), lane);
    }
}

#[test]
fn done_behavior_item_ignores_every_fact_repeatedly() {
    assert_done_ignores_every_fact(Lane::Behavior);
}

#[test]
fn done_mechanical_item_ignores_every_fact_repeatedly() {
    assert_done_ignores_every_fact(Lane::Mechanical);
}

#[test]
fn identical_lane_and_fact_stream_produce_identical_results() {
    for lane in [Lane::Behavior, Lane::Mechanical] {
        let mut first = Item::new(lane);
        let mut second = Item::new(lane);
        let stream = ALL_FACTS
            .into_iter()
            .rev()
            .chain(path(lane).iter().map(|&(_, fact, _)| fact))
            .chain(ALL_FACTS);
        for fact in stream {
            assert_eq!(first.apply(fact), second.apply(fact));
            assert_eq!(first.state(), second.state());
            assert_eq!(first.lane(), lane);
            assert_eq!(second.lane(), lane);
        }
        assert_eq!(first.state(), State::Done);
        assert_eq!(second.state(), State::Done);
    }
}
