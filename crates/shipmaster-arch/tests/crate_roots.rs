//! Crate-root panic blocks on fixtures, with the blueprint's real roots as a control.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use shipmaster_arch::panic_block_violations;
use toml::Table;

const BLOCK: &str = "#![forbid(\n    clippy::unwrap_used,\n    clippy::expect_used,\n    clippy::panic,\n    clippy::unreachable,\n    clippy::todo,\n    clippy::unimplemented,\n    reason = \"product code returns an error and never panics; tests may (item 075)\"\n)]\n";
const PRINT_BLOCK: &str = "#![forbid(\n    clippy::print_stdout,\n    clippy::print_stderr,\n    clippy::dbg_macro,\n    reason = \"write through say or show, which ignore a failed write (item 063)\"\n)]\n";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn blueprint_crates(root: &Path) -> BTreeSet<String> {
    let blueprint: Table = fs::read_to_string(root.join("architecture/blueprint.toml"))
        .expect("read architecture blueprint")
        .parse()
        .expect("blueprint TOML");
    blueprint["layers"]
        .as_table()
        .expect("blueprint layers")
        .values()
        .flat_map(|layer| {
            layer["crates"]
                .as_array()
                .expect("layer crates")
                .iter()
                .map(|name| name.as_str().expect("crate name").to_owned())
        })
        .collect()
}

fn crate_roots(root: &Path, crates: &BTreeSet<String>) -> Vec<(String, String)> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata JSON");
    let workspace = metadata["workspace_root"]
        .as_str()
        .expect("workspace root")
        .replace('\\', "/");
    let prefix = format!("{}/", workspace.trim_end_matches('/'));
    let mut roots = Vec::new();
    for package in metadata["packages"].as_array().expect("packages") {
        let name = package["name"].as_str().expect("package name");
        if !crates.contains(name) {
            continue;
        }
        for target in package["targets"].as_array().expect("targets") {
            let kinds = target["kind"].as_array().expect("target kinds");
            if kinds.iter().all(|kind| {
                matches!(
                    kind.as_str().expect("target kind"),
                    "test" | "bench" | "example" | "custom-build"
                )
            }) {
                continue;
            }
            let source = target["src_path"]
                .as_str()
                .expect("target source path")
                .replace('\\', "/");
            let relative = source
                .strip_prefix(&prefix)
                .expect("crate root under metadata workspace root");
            roots.push((name.to_owned(), relative.to_owned()));
        }
    }
    roots.sort();
    roots
}

fn missing(path: &str) -> String {
    format!(
        "`{path}` is a crate root without item 075's panic block: its leading inner attributes do not include it. Fix: copy the `#![forbid(clippy::unwrap_used, …)]` block of crates/shipmaster-core/src/lib.rs, unchanged, after the module comment and before the first item (`deny` in place of `forbid` only for an exception, item 075 choice 5)."
    )
}

#[test]
fn crate_roots_without_the_panic_block_are_refused() {
    let roots = [
        (
            "crates/a/src/lib.rs",
            "//! A.\n\npub fn f() {}\n".to_owned(),
        ),
        (
            "crates/b/src/main.rs",
            format!("//! B.\n{PRINT_BLOCK}\nfn main() {{}}\n"),
        ),
        (
            "crates/c/src/lib.rs",
            BLOCK.replace("    clippy::todo,\n", ""),
        ),
        (
            "crates/d/src/lib.rs",
            BLOCK.lines().map(|line| format!("// {line}\n")).collect(),
        ),
        (
            "crates/e/src/lib.rs",
            BLOCK.replace("#![forbid(", "#![warn("),
        ),
        (
            "crates/f/src/lib.rs",
            BLOCK.replace("(item 075)", "(item 999)"),
        ),
        (
            "crates/g/src/lib.rs",
            format!("const BLOCK: &str = {BLOCK:?};\n"),
        ),
        ("crates/h/src/lib.rs", format!("mod inner {{\n{BLOCK}}}\n")),
        ("crates/i/src/lib.rs", format!("use std::fmt;\n{BLOCK}")),
    ];
    let borrowed: Vec<_> = roots
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    assert_eq!(
        panic_block_violations(&borrowed),
        roots
            .iter()
            .map(|(path, _)| missing(path))
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_panic_block_passes_in_its_forms() {
    let roots = [
        ("crates/core/src/lib.rs", format!("//! Core.\n//!\n//! More.\n{BLOCK}\n#[derive(Debug)]\npub enum Lane {{}}\n")),
        ("crates/cli/src/main.rs", format!("//! Orq.\n{PRINT_BLOCK}{BLOCK}\nuse std::fmt;\n")),
        ("crates/agent/src/lib.rs", format!("{BLOCK}\nuse shipmaster_core::Refusal;\n")),
        ("crates/one/src/lib.rs", "//! One.\n#![forbid(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unreachable, clippy::todo, clippy::unimplemented, reason = \"product code returns an error and never panics; tests may (item 075)\")]\npub fn f() {}\n".to_owned()),
        ("crates/deny/src/lib.rs", format!("//! Exception.\n{}", BLOCK.replace("#![forbid(", "#![deny("))),
        ("crates/order/src/lib.rs", BLOCK.replace("    clippy::unwrap_used,\n    clippy::expect_used,\n", "    clippy::expect_used,\n    clippy::unwrap_used,\n")),
    ];
    let borrowed: Vec<_> = roots
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    assert_eq!(
        panic_block_violations(&borrowed),
        vec![missing("crates/order/src/lib.rs")]
    );
}

#[test]
fn every_crate_root_holds_the_panic_block() {
    let root = repo_root();
    let crates = blueprint_crates(&root);
    let roots = crate_roots(&root, &crates);
    for name in &crates {
        assert!(
            roots.iter().any(|(owner, _)| owner == name),
            "blueprint crate `{name}` has no crate root"
        );
    }
    assert!(
        roots.len() >= 10,
        "expected at least 10 crate roots: {roots:?}"
    );
    for required in [
        "crates/shipmaster-core/src/lib.rs",
        "crates/shipmaster-cli/src/main.rs",
    ] {
        assert!(
            roots.iter().any(|(_, path)| path == required),
            "missing root `{required}`"
        );
    }
    assert!(
        roots.iter().all(|(_, path)| !path.ends_with("build.rs")),
        "build scripts are not crate roots"
    );
    let sources: Vec<_> = roots
        .iter()
        .map(|(_, path)| {
            let text =
                fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
            (path.as_str(), text)
        })
        .collect();
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let found = panic_block_violations(&borrowed);
    assert!(
        found.is_empty(),
        "crate-root panic block violations:\n- {}",
        found.join("\n- ")
    );
}
