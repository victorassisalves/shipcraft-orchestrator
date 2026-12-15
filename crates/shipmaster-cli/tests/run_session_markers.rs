include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::path::Path;
use support::*;

#[test]
fn a_run_gives_its_session_both_markers_with_the_resolved_item_id() {
    for item in ["002", "docs/items/item-002-rounds-and-sha.md"] {
        let c = Case::new("session-marker-resolved-id");
        c.init();
        for (path, content) in [
            (".shipcraft.toml", include_str!("fixtures/shipcraft.toml")),
            (
                "docs/items/item-002-rounds-and-sha.md",
                include_str!("fixtures/item-002-rounds-and-sha.md"),
            ),
            (
                ".shipcraft/briefs/red.md",
                include_str!("fixtures/brief-red.md"),
            ),
            (
                ".shipcraft/briefs/green.md",
                include_str!("fixtures/brief-green.md"),
            ),
        ] {
            c.write(path, content);
        }
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        c.script(
            "shipcraft",
            &format!(
                "case \"$1\" in status) /bin/cat {} ;; *) exit 97 ;; esac",
                quote(&fixture("status.txt")),
            ),
        );
        let record = c.root.join("codex.env");
        c.script(
            "codex",
            &format!("/usr/bin/env > {}\nexit 97", quote(&record)),
        );
        c.script("claude", "exit 97");
        let output = c
            .clean_command(
                Path::new(env!(concat!("CARGO_BIN_EXE_", me!()))),
                &c.project,
            )
            .env("PATH", c.child_path())
            .args(["run", c.project.to_str().unwrap(), item])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(
            text(&output.stdout).contains(concat!(me!(), ": red ended: exit 97")),
            "{output:?}"
        );
        assert!(
            record.exists(),
            "the fake codex must run in the project: {output:?}"
        );
        let env = fs::read_to_string(record).unwrap();
        let mut markers: Vec<_> = env
            .lines()
            .filter(|l| l.starts_with("ORQ_SESSION=") || l.starts_with("SHIPMASTER_SESSION="))
            .collect();
        markers.sort();
        assert_eq!(
            markers,
            ["ORQ_SESSION=002", "SHIPMASTER_SESSION=002"],
            "{item}"
        );
        assert!(!env.contains("outer-marker"));
    }
}
