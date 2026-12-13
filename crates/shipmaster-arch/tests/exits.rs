//! Item 081: process endings belong to main's return value.
use shipmaster_arch::exit_violations;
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

fn message(path: &str, name: &str) -> String {
    format!(
        "`{path}` calls `{name}`; only `main` ends the process, by returning its exit code (ADR-012, item 081). Fix: return the result to the entry point and let its `main` return the code."
    )
}

#[test]
fn exits_in_product_code_are_named() {
    let a = "crates/x/src/a.rs";
    let b = "crates/y/src/b.rs";
    let c = "crates/z/src/c.rs";
    assert_eq!(
        exit_violations(&[
            (
                a,
                "fn f() {\n    std::process::exit(1);\n}\nfn g() {\n    std::process::abort();\n}\n"
            ),
            (
                b,
                "use std::process::{exit, ExitCode};\nfn h() -> ExitCode {\n    unsafe { libc::_exit(0) };\n    exit(2);\n}\n"
            ),
            (
                c,
                "use std::process::ExitCode;\n// std::process::exit(1)\nfn main() -> ExitCode {\n    ExitCode::from(exit_code(1))\n}\nfn exit_code(n: u8) -> u8 {\n    n\n}\nfn libc_exit() {}\n"
            ),
        ]),
        vec![
            message(a, "process::exit"),
            message(a, "process::abort"),
            message(b, "process::exit"),
            message(b, "libc::_exit")
        ]
    );
}

#[test]
fn no_crate_outside_tooling_ends_the_process() {
    let root = repo_root();
    let crates: BTreeSet<_> = layer_crates(&root)
        .into_iter()
        .filter(|(name, _)| name != "tooling")
        .flat_map(|(_, crates)| crates)
        .collect();
    assert!(
        crates.len() >= 10,
        "expected at least 10 non-tooling crates"
    );
    let sources = sources(&root, &crates);
    assert!(
        sources.len() > 40,
        "expected more than 40 product source files"
    );
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let found = exit_violations(&borrowed);
    assert!(
        found.is_empty(),
        "process endings in product code:\n- {}",
        found.join("\n- ")
    );
}
