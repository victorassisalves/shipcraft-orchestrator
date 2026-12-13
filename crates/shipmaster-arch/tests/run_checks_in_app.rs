//! Item 100: entry points cannot bypass the write run safety rules.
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
fn the_entry_layer_leaves_the_write_run_checks_to_orq_app() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let sources = sources(&root, layers.get("entry").expect("entry layer"));
    assert!(
        sources
            .iter()
            .any(|(name, _)| name == "crates/shipmaster-cli/src/main.rs")
    );
    let mut violations = Vec::new();
    for (name, source) in sources {
        for (index, line) in source.lines().enumerate() {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            for needle in [
                "run_checks",
                "RunChecked",
                "RunOrder",
                "item_lock",
                "mem::forget",
            ] {
                if code.contains(needle) {
                    violations.push(format!(
                        "{name}:{}: `{needle}` in {}",
                        index + 1,
                        code.trim()
                    ));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "write run checks remain in entry:\n{}",
        violations.join("\n")
    );
}

fn code(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn public_functions(source: &str) -> Vec<&str> {
    let mut remaining = source;
    let mut found = Vec::new();
    while let Some(start) = remaining.find("pub fn ") {
        remaining = &remaining[start..];
        let end = remaining.find(['{', ';']).expect("function signature ends");
        found.push(&remaining[..end]);
        remaining = &remaining[end + 1..];
    }
    found
}

fn has_receiver(signature: &str) -> bool {
    let parameters = signature.split_once('(').expect("function parameters").1;
    let first = parameters.split([',', ')']).next().unwrap().trim();
    matches!(first, "self" | "mut self" | "&self" | "&mut self")
}

fn returns(signature: &str, name: &str) -> bool {
    signature
        .split_once("->")
        .is_some_and(|(_, result)| result.contains(name))
}

fn function_name(signature: &str) -> &str {
    signature
        .strip_prefix("pub fn ")
        .unwrap()
        .split('(')
        .next()
        .unwrap()
        .trim()
}

#[test]
fn only_check_and_prepare_hands_out_a_prepared_run() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let sources = sources(&root, layers.get("app").expect("app layer"));
    assert!(
        sources
            .iter()
            .any(|(name, _)| name == "crates/shipmaster-app/src/run.rs")
    );
    let mut violations = Vec::new();
    for (name, source) in sources {
        let code = code(&source);
        for signature in public_functions(&code) {
            if !has_receiver(signature)
                && returns(signature, "PreparedRun")
                && !(name == "crates/shipmaster-app/src/run.rs"
                    && function_name(signature) == "check_and_prepare")
            {
                violations.push(format!("{name}: {signature}"));
            }
        }
        if code.contains("pub struct RunOrder") {
            violations.push(format!("{name}: pub struct RunOrder"));
        }
        let mut remaining = code.as_str();
        while let Some(start) = remaining.match_indices("impl").find_map(|(index, _)| {
            let before = remaining[..index].chars().next_back();
            let after = remaining[index + 4..].chars().next();
            (before.is_none_or(|c| !c.is_alphanumeric() && c != '_')
                && after.is_some_and(|c| c.is_whitespace() || c == '<'))
            .then_some(index)
        }) {
            remaining = &remaining[start..];
            let open = remaining.find('{').expect("impl body");
            let header = &remaining[..open];
            if header.contains("for PreparedRun") {
                violations.push(format!("{name}: {header}"));
            }
            if header.trim() == "impl PreparedRun" {
                let mut depth = 1;
                let body_start = open + 1;
                let close = remaining[body_start..]
                    .char_indices()
                    .find_map(|(index, ch)| {
                        match ch {
                            '{' => depth += 1,
                            '}' => depth -= 1,
                            _ => {}
                        }
                        (depth == 0).then_some(body_start + index)
                    })
                    .expect("matching impl brace");
                for signature in public_functions(&remaining[body_start..close]) {
                    if !has_receiver(signature) && returns(signature, "Self") {
                        violations.push(format!("{name}: impl PreparedRun: {signature}"));
                    }
                }
            }
            remaining = &remaining[open + 1..];
        }
    }
    assert!(
        violations.is_empty(),
        "unchecked prepared run constructors:\n{}",
        violations.join("\n")
    );
}
