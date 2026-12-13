//! Source guardrails on fixtures, with the real workspace as controls.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use shipmaster_arch::{core_purity_violations, unit_test_violations};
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

fn impure(path: &str, what: &str) -> String {
    format!(
        "`{path}` uses `{what}`, which the core may not use: it reaches the outside only \
         through ports (ADR-004, ADR-012). Fix: put the work behind a port in the core and \
         implement the port in an adapter."
    )
}

fn in_src(path: &str, what: &str) -> String {
    format!(
        "`{path}` has `{what}`, a test in src/, where the Shipcraft lock does not see it \
         (.shipcraft.toml `test_globs`). Fix: move the test to the crate's tests/ folder."
    )
}

#[test]
fn core_sources_that_reach_the_outside_are_refused() {
    let found = core_purity_violations(&[
        (
            "src/a.rs",
            "use std::fs;\nuse std::io::Write;\n\nfn f() {\n    std::fs::read(\"x\").ok();\n    std::process::Command::new(\"x\");\n}\n",
        ),
        (
            "src/b.rs",
            "use std::{\n    collections::BTreeMap,\n    env,\n    path::Path,\n    time::SystemTime,\n};\nuse std::time::{Duration, Instant};\n",
        ),
        (
            "src/c.rs",
            "fn f(x: &mut std :: net :: TcpStream) {\n    let now = ::std::time::SystemTime::now();\n    println!(\"{now:?}\");\n    eprint!(\"x\");\n    dbg!(x);\n    std::thread::sleep(std::time::Duration::ZERO);\n}\n",
        ),
        ("src/d.rs", "use std::os::unix::fs::PermissionsExt;\n"),
    ]);
    assert_eq!(
        found,
        vec![
            impure("src/a.rs", "std::fs"),
            impure("src/a.rs", "std::io"),
            impure("src/a.rs", "std::process"),
            impure("src/b.rs", "std::env"),
            impure("src/b.rs", "std::time::Instant"),
            impure("src/b.rs", "std::time::SystemTime"),
            impure("src/c.rs", "std::net"),
            impure("src/c.rs", "std::thread"),
            impure("src/c.rs", "std::time::SystemTime"),
            impure("src/c.rs", "dbg!"),
            impure("src/c.rs", "eprint!"),
            impure("src/c.rs", "println!"),
            impure("src/d.rs", "std::os"),
        ]
    );
}

#[test]
fn absolute_std_paths_are_refused_like_std() {
    let path = "crates/shipmaster-core/src/example.rs";
    let found = core_purity_violations(&[(
        path,
        "use ::std::{env, fs};\nuse ::std::time::{Instant, SystemTime};\n\nfn f() {\n    let _ = ::std::process::id();\n}\n",
    )]);
    assert_eq!(
        found,
        vec![
            impure(path, "std::env"),
            impure(path, "std::fs"),
            impure(path, "std::process"),
            impure(path, "std::time::Instant"),
            impure(path, "std::time::SystemTime"),
        ]
    );
}

#[test]
fn pure_sources_and_comments_pass() {
    assert!(core_purity_violations(&[("src/e.rs", "//! Reads std::fs through a port.\nuse std::fmt::Write;\nuse std::iter;\nuse std::ops::Range;\nuse std::path::{Path, PathBuf};\nuse std::time::Duration;\n\n/// Never calls println! or std::env::var.\nfn f(s: &mut String, evidence: &dyn Fn(&Path) -> bool) -> Option<Duration> {\n    writeln!(s, \"x\").ok(); // dbg!(s)\n    let _ = evidence(Path::new(\"a\")); // std::process\n    my_println!();\n    None\n}\n\nfn g(f: &mut std::fmt::Formatter<'_>, process: u8) -> std::fmt::Result {\n    write!(f, \"{}\", process)\n}\n")]).is_empty());
}

#[test]
fn the_core_layer_sources_are_pure() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let crates = &layers["core"];
    assert!(!crates.is_empty(), "core layer must contain crates");
    let sources = sources(&root, crates);
    assert!(sources.len() > 1, "expected multiple core source files");
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let found = core_purity_violations(&borrowed);
    assert!(
        found.is_empty(),
        "core purity violations:\n- {}",
        found.join("\n- ")
    );
}

#[test]
fn tests_in_src_are_refused() {
    let found = unit_test_violations(&[
        (
            "crates/x/src/lib.rs",
            "pub fn f() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n",
        ),
        ("crates/x/src/b.rs", "# [ test ]\nfn t() {}\n"),
        (
            "crates/x/src/c.rs",
            "// #[test]\n/// #[cfg(test)]\n#[cfg(feature = \"x\")]\nfn f() {}\n",
        ),
    ]);
    assert_eq!(
        found,
        vec![
            in_src("crates/x/src/lib.rs", "#[cfg(test)]"),
            in_src("crates/x/src/lib.rs", "#[test]"),
            in_src("crates/x/src/b.rs", "#[test]"),
        ]
    );
}

#[test]
fn no_product_crate_has_tests_in_src() {
    let root = repo_root();
    let crates = layer_crates(&root)
        .into_iter()
        .filter(|(name, _)| name != "tooling")
        .flat_map(|(_, crates)| crates)
        .collect();
    let sources = sources(&root, &crates);
    assert!(sources.len() > 10, "expected product source files");
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let found = unit_test_violations(&borrowed);
    assert!(
        found.is_empty(),
        "tests in product src/:\n- {}",
        found.join("\n- ")
    );
}
