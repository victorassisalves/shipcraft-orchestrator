//! Item 095: the app layer owns run state without global storage or progress parsing.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use toml::Table;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn layer_crates(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let path = root.join("architecture/blueprint.toml");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let blueprint: Table = text.parse().expect("blueprint TOML");
    blueprint["layers"]
        .as_table()
        .expect("blueprint layers")
        .iter()
        .map(|(name, layer)| {
            let crates = layer["crates"]
                .as_array()
                .expect("layer crates")
                .iter()
                .map(|name| name.as_str().expect("crate name").to_owned())
                .collect();
            (name.clone(), crates)
        })
        .collect()
}

fn sources(root: &Path, crates: &BTreeSet<String>) -> Vec<(String, String)> {
    fn visit(root: &Path, directory: &Path, found: &mut Vec<(String, String)>) {
        for entry in
            fs::read_dir(directory).unwrap_or_else(|e| panic!("{}: {e}", directory.display()))
        {
            let path = entry.expect("source directory entry").path();
            if path.is_dir() {
                visit(root, &path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let relative = path
                    .strip_prefix(root)
                    .expect("source under repository root")
                    .to_str()
                    .expect("UTF-8 source path")
                    .replace('\\', "/");
                let text =
                    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                found.push((relative, text));
            }
        }
    }

    let mut found = Vec::new();
    for name in crates {
        let directory = root.join("crates").join(name).join("src");
        assert!(directory.is_dir(), "crate `{name}` has no src/ directory");
        visit(root, &directory, &mut found);
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

#[test]
fn the_app_layer_keeps_no_run_state_in_statics_and_reads_no_progress_line() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let crates = layers.get("app").expect("app layer in blueprint");
    let sources = sources(&root, crates);
    assert!(
        sources
            .iter()
            .any(|(name, _)| name == "crates/shipmaster-app/src/lib.rs")
    );
    let mut violations = Vec::new();
    for (name, source) in sources {
        for (index, line) in source.lines().enumerate() {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            let trimmed = code.trim_start();
            let declaration = ["pub ", "pub(crate) ", "pub(super) "]
                .iter()
                .find_map(|prefix| trimmed.strip_prefix(prefix))
                .unwrap_or(trimmed);
            let without_usage =
                code.replace(concat!(r#"strip_prefix(""#, me!(), r#": usage: ")"#), "");
            if declaration.starts_with("static ")
                || [
                    "thread_local!",
                    "OnceLock",
                    "LazyLock",
                    "OnceCell",
                    "lazy_static",
                ]
                .iter()
                .any(|needle| code.contains(needle))
                || [
                    concat!(r#"strip_prefix(""#, me!(), r#": "#),
                    concat!(r#"starts_with(""#, me!(), r#": "#),
                    concat!(r#"starts_with(&format!(""#, me!(), r#": "#),
                ]
                .iter()
                .any(|needle| without_usage.contains(needle))
            {
                violations.push(format!("{name}:{}: {}", index + 1, code.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "app run-state storage or progress parsing remains:\n{}",
        violations.join("\n")
    );
}
