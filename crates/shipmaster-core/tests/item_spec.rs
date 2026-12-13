use shipmaster_core::{ItemSpec, Lane};

#[test] // AC 28
fn item_spec_trims_interface_and_preserves_blank_and_none() {
    for (interface, expected) in [
        (Some("\n  fn run();\n\n"), Some("fn run();")),
        (Some("  \n "), Some("")),
        (None, None),
    ] {
        let item = ItemSpec::new("900", "t", Lane::Behavior, interface);
        assert_eq!(item.interface(), expected, "input: {interface:?}");
    }
}
