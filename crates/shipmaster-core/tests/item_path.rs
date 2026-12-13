use shipmaster_core::{ItemSpec, Lane};
#[test] // AC 1
fn path_is_additive_and_part_of_item_identity() {
    let item = ItemSpec::new("006", "Run RED", Lane::Behavior, Some("fn run();"));
    assert_eq!(item.path(), None);
    let with = item.clone().with_path("docs/items/item-006-run-red.md");
    assert_eq!(with.path(), Some("docs/items/item-006-run-red.md"));
    assert_eq!(with.id(), item.id());
    assert_eq!(with.title(), item.title());
    assert_eq!(with.lane(), item.lane());
    assert_eq!(with.interface(), item.interface());
    assert_ne!(with, item);
    assert_ne!(with, item.with_path("other.md"));
}
