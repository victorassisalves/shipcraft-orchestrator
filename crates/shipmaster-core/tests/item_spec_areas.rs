use shipmaster_core::{Areas, ItemSpec, Lane};

#[test] // AC 1: the additive API defaults, replaces, preserves and compares areas.
fn declared_areas_default_to_whole_and_replace_without_changing_other_fields() {
    let original = ItemSpec::new("900", "t", Lane::Behavior, None);
    assert_eq!(original.areas(), &Areas::whole());
    let named = original.clone().with_areas(Areas::named(&["x"]));
    assert_eq!(named.areas().names(), ["x"]);
    assert_eq!(named.id(), original.id());
    assert_eq!(named.title(), original.title());
    assert_eq!(named.lane(), original.lane());
    assert_eq!(named.interface(), original.interface());
    assert_eq!(named.path(), original.path());
    assert_ne!(named, original);
    let a = Areas::named(&["x"]);
    let path_first = original.clone().with_path("p.md").with_areas(a.clone());
    assert_eq!(path_first.path(), Some("p.md"));
    assert_eq!(path_first, original.with_areas(a).with_path("p.md"));

    let populated =
        ItemSpec::new("901", "other", Lane::Mechanical, Some("fn run();")).with_path("other.md");
    let replaced = populated
        .clone()
        .with_areas(Areas::named(&["y"]))
        .with_areas(Areas::named(&["x"]));
    assert_eq!(replaced, populated.clone().with_areas(Areas::named(&["x"])));
    assert_eq!(replaced.with_areas(Areas::whole()), populated);
}
