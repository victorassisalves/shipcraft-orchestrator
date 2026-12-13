#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{CiConfig, CiMode, ToolError};
use std::fs;
use support::*;
const LOCAL: &str = "[execution]\nci = \"local\"\nreview = \"local\"\n";
const RECHECK: &str = "shipcraft_min = \"2.99\"\n[execution]\nci = \"github\"\nreview = \"local\"\nsuite_checks = [\"suite\", \"lint check\"]\n";
fn recheck() -> CiMode {
    CiMode::Recheck(vec!["suite".into(), "lint check".into()])
}
fn cli(c: &Case) -> ShipcraftCli {
    ShipcraftCli::with_program(&c.project, &c.root.join("missing-program"))
}
fn project(c: &Case, base: Option<&str>, tree: Option<&str>) {
    c.init();
    c.write("README.md", "word\n");
    if let Some(base) = base {
        c.write(".shipcraft.toml", base);
    }
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "base"]);
    c.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    if let Some(tree) = tree {
        c.write(".shipcraft.toml", tree);
    } else if c.project.join(".shipcraft.toml").exists() {
        fs::remove_file(c.project.join(".shipcraft.toml")).unwrap();
    }
}
#[test]
fn the_base_names_the_suite_checks_in_order() {
    let c = Case::new("ci-base-recheck");
    project(&c, Some(RECHECK), Some(LOCAL));
    assert_eq!(cli(&c).ci_mode("main"), Ok(recheck()));
}
#[test]
fn the_base_config_wins_over_the_working_tree() {
    let c = Case::new("ci-base-local");
    project(&c, Some(LOCAL), Some(RECHECK));
    assert_eq!(cli(&c).ci_mode("main"), Ok(CiMode::Status));
}
#[test]
fn without_the_base_or_its_file_the_working_tree_is_read() {
    for n in 0..3 {
        let c = Case::new(&format!("ci-fallback-{n}"));
        match n {
            0 => {
                c.init();
                c.write(".shipcraft.toml", RECHECK);
            }
            1 => project(&c, None, Some(RECHECK)),
            _ => project(&c, None, None),
        }
        assert_eq!(
            cli(&c).ci_mode("main"),
            Ok(if n == 2 { CiMode::Status } else { recheck() }),
            "subcase {n}"
        );
    }
}
#[test]
fn only_github_with_named_checks_is_recheck() {
    for base in [
        "[execution]\nci = \"github\"\n",
        "[execution]\nci = \"github\"\nsuite_checks = []\n",
        "[execution]\nci = \"local\"\nsuite_checks = [\"suite\"]\n",
        "shipcraft_min = \"2.99\"\n",
        "[execution]\nci = \"off\"\nsuite_checks = [\"suite\"]\n",
    ] {
        let c = Case::new("ci-status-mode");
        project(&c, Some(base), Some(RECHECK));
        assert_eq!(cli(&c).ci_mode("main"), Ok(CiMode::Status), "{base}");
    }
}
#[test]
fn a_ci_config_orq_cannot_read_is_refused() {
    for base in [
        "[execution]\nci = \"github\"\nsuite_checks = \"suite\"\n",
        "[execution]\nci = \"github\"\nsuite_checks = [\"suite\", 1]\n",
        "execution = \"github\"\n",
        "[execution\nci = \"github\"\n",
    ] {
        let c = Case::new("ci-invalid-config");
        project(&c, Some(base), Some(LOCAL));
        match cli(&c).ci_mode("main") {
            Err(ToolError::Failed { what, detail }) => {
                assert_eq!(what, "shipcraft config", "{base}");
                assert!(!detail.is_empty(), "{base}");
            }
            other => panic!("{base}: {other:?}"),
        }
    }
}
