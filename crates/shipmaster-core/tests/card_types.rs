use shipmaster_core::*;
use std::path::Path;
#[test] // 1
fn gaps_counts_and_text_are_ordered() {
    use DiscoveryGap::*;
    for (g, n, t) in [
        (Unread, "unread", "the item file cannot be read"),
        (Section, "section", "no ## Discovery card section"),
        (
            Problem,
            "problem",
            "no Problem bullet with text under ## Discovery card",
        ),
        (
            Signal,
            "signal",
            "no Success signal bullet with text under ## Discovery card",
        ),
        (
            Criteria,
            "criteria",
            "no numbered line under ## Acceptance criteria",
        ),
    ] {
        assert_eq!((g.name(), g.text()), (n, t));
    }
    let c = DiscoveryCard::new(true, true, true, 3);
    assert!(c.complete());
    assert!(c.gaps().is_empty());
    assert_eq!(c.criteria(), 3);
    assert_eq!(c.text(), "");
    for p in [false, true] {
        for s in [false, true] {
            let c = DiscoveryCard::new(false, p, s, 2);
            assert_eq!(c.gaps(), [Section]);
            assert_eq!(c.criteria(), 2);
            assert!(!c.complete());
        }
    }
    assert_eq!(DiscoveryCard::new(true, false, true, 1).gaps(), [Problem]);
    let c = DiscoveryCard::new(true, false, false, 0);
    assert_eq!(c.gaps(), [Problem, Signal, Criteria]);
    assert_eq!(
        c.text(),
        "no Problem bullet with text under ## Discovery card, no Success signal bullet with text under ## Discovery card, no numbered line under ## Acceptance criteria"
    );
    let c = DiscoveryCard::unread();
    assert_eq!(c.gaps(), [Unread]);
    assert_eq!(c.criteria(), 0);
    assert!(!c.complete());
    assert_eq!(c.text(), "the item file cannot be read");
}
#[test] // 2
fn builders_replace_card_and_keep_other_values() {
    let s = ItemSpec::new("900", "t", Lane::Behavior, None);
    assert_eq!(
        s.card().gaps(),
        [DiscoveryGap::Section, DiscoveryGap::Criteria]
    );
    let s = s
        .with_path("docs/items/item-900-t.md")
        .with_areas(Areas::named(&["cli"]));
    let before = s.clone();
    let s = s
        .with_card(DiscoveryCard::unread())
        .with_card(DiscoveryCard::new(true, true, true, 4));
    assert!(s.card().complete());
    assert_eq!(s.card().criteria(), 4);
    assert_eq!(
        (
            s.id(),
            s.title(),
            s.lane(),
            s.interface(),
            s.path(),
            s.areas()
        ),
        (
            before.id(),
            before.title(),
            before.lane(),
            before.interface(),
            before.path(),
            before.areas()
        )
    );
    let p = QueueProject::new("p1", 2).with_path(Path::new("/p1"));
    assert!(!p.card_gate());
    let p = p.with_card_gate().with_card_gate();
    assert!(p.card_gate());
    assert_eq!(
        (p.name(), p.wip(), p.path()),
        ("p1", 2, Some(Path::new("/p1")))
    );
}
