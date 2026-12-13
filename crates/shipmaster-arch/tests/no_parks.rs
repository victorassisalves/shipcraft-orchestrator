//! Item 097: the final entry boundary and its application re-exports.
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
fn the_app_and_entry_layers_park_no_thread() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let crates = layers["app"]
        .union(&layers["entry"])
        .cloned()
        .collect::<BTreeSet<_>>();
    assert!(crates.len() >= 2);
    let mut found = vec![];
    for (path, text) in sources(&root, &crates) {
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            for needle in ["thread::park", "wait_forever", "park_forever"] {
                if code.contains(needle) {
                    found.push(format!("{path}:{}: {needle}", n + 1));
                }
            }
        }
    }
    assert!(found.is_empty(), "parks in app/entry: {found:?}");
}
