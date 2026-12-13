use std::fs;
use std::path::Path;
use toml::Table;

#[test]
fn clippy_toml_bans_std_env_args() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    assert!(
        root.join("Cargo.toml").is_file(),
        "repository root not found (stale test binary? cargo clean -p shipmaster-arch)"
    );
    let config: Table = fs::read_to_string(root.join("clippy.toml"))
        .expect("workspace clippy.toml must exist")
        .parse()
        .expect("clippy.toml must be a TOML table");
    let methods = config
        .get("disallowed-methods")
        .and_then(|value| value.as_array())
        .expect("disallowed-methods must be an array");
    let bans: Vec<_> = methods
        .iter()
        .filter_map(|value| value.as_table())
        .filter(|table| {
            table.get("path").and_then(|value| value.as_str()) == Some("std::env::args")
        })
        .collect();
    assert_eq!(bans.len(), 1, "exactly one table must ban std::env::args");
    assert!(
        bans[0]
            .get("reason")
            .and_then(|value| value.as_str())
            .is_some_and(|reason| !reason.trim().is_empty()),
        "the ban must explain why"
    );
    assert!(
        !methods
            .iter()
            .any(|value| value.get("path").and_then(|value| value.as_str())
                == Some("std::env::args_os")),
        "args_os must remain available"
    );
    let manifest: Table = fs::read_to_string(root.join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    if let Some(clippy) = manifest
        .get("workspace")
        .and_then(|value| value.get("lints"))
        .and_then(|value| value.get("clippy"))
        .and_then(|value| value.as_table())
    {
        assert!(
            !clippy.contains_key("disallowed_methods"),
            "the ban must not be overridden"
        );
        assert!(
            !clippy.contains_key("disallowed-methods"),
            "the ban must not be overridden"
        );
    }
}
