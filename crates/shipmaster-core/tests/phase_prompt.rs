use shipmaster_core::{ItemSpec, Lane, Phase, PhasePrompt};
const RED: &str = include_str!("fixtures/brief-red.md");
const GREEN: &str = include_str!("fixtures/brief-green.md");
const ITEM_PATH: &str = "docs/items/item-900-gate-echo.md";
fn item(interface: Option<&str>) -> ItemSpec {
    ItemSpec::new("900", "Gate echo", Lane::Behavior, interface)
}
fn prompt(brief: &str) -> PhasePrompt {
    PhasePrompt::new(
        Phase::Red,
        brief,
        &item(Some("pub fn gate_echo(x: u8) -> u8;")),
        ITEM_PATH,
    )
}
#[test] // AC 1
fn red_prompt_matches_the_entire_literal_layout() {
    let expected = [
        "You are the RED session. Follow the phase brief below, for the item after it.",
        "", "----- .shipcraft/briefs/red.md -----", RED.trim_end_matches(['\n', '\r']),
        "----- end of .shipcraft/briefs/red.md -----", "", "Item 900: Gate echo",
        "Item file: docs/items/item-900-gate-echo.md", "",
        "----- frozen interface (from the item file: the tests call it, and no phase changes it) -----",
        "pub fn gate_echo(x: u8) -> u8;", "----- end of frozen interface -----", "",
        "Environment variables (names only): ANTHROPIC_API_KEY, OPENAI_API_KEY",
        "Do this phase only, and start no other session.",
    ].join("\n");
    let got = prompt(RED)
        .with_env_names(&[
            "OPENAI_API_KEY=sk-test-not-a-secret",
            "ANTHROPIC_API_KEY",
            "OPENAI_API_KEY",
        ])
        .to_string();
    assert_eq!(got, expected);
    assert_eq!(
        got,
        prompt(RED)
            .with_env_names(&[
                "OPENAI_API_KEY=sk-test-not-a-secret",
                "ANTHROPIC_API_KEY",
                "OPENAI_API_KEY"
            ])
            .to_string()
    );
}
#[test] // AC 2
fn green_markers_and_red_cache_prefix_are_phase_specific() {
    let green = PhasePrompt::new(Phase::Green, GREEN, &item(None), "shown path").to_string();
    assert!(green.starts_with("You are the GREEN session. Follow the phase brief below, for the item after it.\n\n----- .shipcraft/briefs/green.md -----\n"));
    assert!(green.contains("\n----- end of .shipcraft/briefs/green.md -----\n\n"));
    let first = prompt(RED).to_string();
    let second = PhasePrompt::new(
        Phase::Red,
        RED,
        &ItemSpec::new("901", "Other", Lane::Mechanical, None),
        "other.md",
    )
    .to_string();
    let marker = "----- end of .shipcraft/briefs/red.md -----\n\n";
    let end = first.find(marker).expect("brief end marker") + marker.len();
    assert_eq!(&first[..end], &second[..end]);
    assert_ne!(&first[end..], &second[end..]);
}
#[test] // AC 3a
fn brief_keeps_internal_bytes_and_only_drops_trailing_cr_lf() {
    for (brief, kept) in [
        (
            "  lead\n\n```sh\nx\n```\n----- fake -----\n\n\n\r\n",
            "  lead\n\n```sh\nx\n```\n----- fake -----",
        ),
        ("", ""),
        ("keep spaces  \n\r", "keep spaces  "),
    ] {
        assert!(prompt(brief).to_string().contains(&format!("----- .shipcraft/briefs/red.md -----\n{kept}\n----- end of .shipcraft/briefs/red.md -----")));
    }
}
#[test] // AC 3b
fn interface_keeps_fences_and_absent_or_blank_uses_one_line() {
    let text = "```rust\n## Not a heading\nfn run();\n```";
    let spec = item(Some(text));
    let got = PhasePrompt::new(Phase::Red, "", &spec, ITEM_PATH).to_string();
    assert!(got.contains(&format!(
        "\n{}\n----- end of frozen interface -----",
        spec.interface().unwrap()
    )));
    for interface in [None, Some(""), Some("   ")] {
        let got = PhasePrompt::new(Phase::Red, "", &item(interface), ITEM_PATH).to_string();
        assert!(got.contains(
            "\nNo frozen interface in the item file.\n\nEnvironment variables (names only): none\n"
        ));
        assert!(!got.contains("----- frozen interface"));
        assert!(!got.contains("----- end of frozen interface"));
    }
}
#[test] // AC 4a
fn environment_names_are_sorted_unique_and_never_include_values() {
    let got = prompt(RED)
        .with_env_names(&["TOKEN=s3cr3t", "PATH", "TOKEN", "A_B=x=y"])
        .to_string();
    assert!(got.contains("\nEnvironment variables (names only): A_B, PATH, TOKEN\n"));
    assert!(!got.contains("s3cr3t"));
    assert!(!got.contains("x=y"));
}
#[test] // AC 4b
fn missing_empty_and_empty_before_equals_names_print_none() {
    for got in [
        prompt(RED),
        prompt(RED).with_env_names(&[]),
        prompt(RED).with_env_names(&["", "=v"]),
    ] {
        assert!(
            got.to_string()
                .contains("\nEnvironment variables (names only): none\n")
        );
    }
}
