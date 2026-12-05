//! Enforces `architecture/blueprint.toml` against every crate manifest.
//! Each failure message says what to change.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml::Table;

struct Layer {
    crates: BTreeSet<String>,
    may_depend_on: BTreeSet<String>,
    /// `None`: no limit on crates.io dependencies.
    external: Option<BTreeSet<String>>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn read_table(path: &Path) -> Table {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn strings(table: &Table, key: &str) -> Option<BTreeSet<String>> {
    table.get(key).map(|value| {
        value
            .as_array()
            .unwrap_or_else(|| panic!("blueprint: `{key}` must be a list"))
            .iter()
            .map(|item| {
                item.as_str()
                    .unwrap_or_else(|| panic!("blueprint: `{key}` must hold strings"))
                    .to_owned()
            })
            .collect()
    })
}

fn layers(root: &Path) -> BTreeMap<String, Layer> {
    let blueprint = read_table(&root.join("architecture/blueprint.toml"));
    let table = blueprint
        .get("layers")
        .and_then(|value| value.as_table())
        .expect("blueprint: a [layers] table");
    table
        .iter()
        .map(|(name, value)| {
            let layer = value.as_table().expect("blueprint: each layer is a table");
            (
                name.clone(),
                Layer {
                    crates: strings(layer, "crates").unwrap_or_default(),
                    may_depend_on: strings(layer, "may_depend_on").unwrap_or_default(),
                    external: strings(layer, "external"),
                },
            )
        })
        .collect()
}

/// Crate name to the package names of its normal and build dependencies, from
/// the JSON of `cargo metadata --no-deps`. Cargo has already resolved what a
/// manifest only implies: target-specific tables, `workspace = true` and
/// renamed dependencies. Dev-dependencies are left out: tests may use helpers
/// the product may not.
fn dependencies_from_metadata(json: &str) -> BTreeMap<String, BTreeSet<String>> {
    let metadata: serde_json::Value = serde_json::from_str(json).expect("cargo metadata JSON");
    let packages = metadata["packages"].as_array().expect("packages");
    packages
        .iter()
        .map(|package| {
            let name = package["name"].as_str().expect("package name").to_owned();
            let dependencies = package["dependencies"]
                .as_array()
                .expect("dependencies")
                .iter()
                .filter(|dependency| dependency["kind"].as_str() != Some("dev"))
                .map(|dependency| dependency["name"].as_str().expect("name").to_owned())
                .collect();
            (name, dependencies)
        })
        .collect()
}

fn workspace_crates(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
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
    dependencies_from_metadata(&String::from_utf8(output.stdout).expect("UTF-8"))
}

fn violations(
    layers: &BTreeMap<String, Layer>,
    crates: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    let mut found = Vec::new();
    let layer_of = |name: &str| {
        layers
            .iter()
            .filter(|(_, layer)| layer.crates.contains(name))
            .map(|(layer_name, _)| layer_name.as_str())
            .collect::<Vec<_>>()
    };

    for (layer_name, layer) in layers {
        for listed in &layer.crates {
            if !crates.contains_key(listed) {
                found.push(format!(
                    "blueprint layer `{layer_name}` lists `{listed}`, which is not in crates/. \
                     Fix: remove it from architecture/blueprint.toml or create the crate."
                ));
            }
        }
        for allowed in &layer.may_depend_on {
            if !layers.contains_key(allowed) {
                found.push(format!(
                    "blueprint layer `{layer_name}` may depend on `{allowed}`, which is not a layer. \
                     Fix: correct the name in architecture/blueprint.toml."
                ));
            }
        }
    }

    for (name, dependencies) in crates {
        let owners = layer_of(name);
        let [owner] = owners.as_slice() else {
            found.push(format!(
                "crate `{name}` is in {} layers; it must be in exactly one. \
                 Fix: list it under one layer's `crates` in architecture/blueprint.toml.",
                owners.len()
            ));
            continue;
        };
        let layer = &layers[*owner];
        for dependency in dependencies {
            if crates.contains_key(dependency) {
                let target = layer_of(dependency);
                let allowed = target
                    .iter()
                    .all(|t| t == owner || layer.may_depend_on.contains(*t));
                if !allowed {
                    found.push(format!(
                        "`{name}` (layer `{owner}`) depends on `{dependency}` (layer `{}`), \
                         which `{owner}` may not use. Fix: move the code behind a port in the \
                         core, or change the blueprint with an ADR.",
                        target.join(", ")
                    ));
                }
            } else if let Some(external) = &layer.external
                && !external.contains(dependency)
            {
                found.push(format!(
                    "`{name}` (layer `{owner}`) depends on the external crate `{dependency}`, \
                     which is not in the layer's `external` list. Fix: keep it in an adapter, \
                     or add it to the list in architecture/blueprint.toml with the reason in the PR."
                ));
            }
        }
    }
    found
}

#[test]
fn every_crate_follows_the_blueprint() {
    let root = repo_root();
    let found = violations(&layers(&root), &workspace_crates(&root));
    assert!(
        found.is_empty(),
        "architecture blueprint violations:\n- {}",
        found.join("\n- ")
    );
}

fn layer(crates: &[&str], may_depend_on: &[&str], external: Option<&[&str]>) -> Layer {
    let set = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
    Layer {
        crates: set(crates),
        may_depend_on: set(may_depend_on),
        external: external.map(set),
    }
}

fn fixture() -> BTreeMap<String, Layer> {
    BTreeMap::from([
        ("core".to_owned(), layer(&["core-a"], &[], Some(&[]))),
        ("entry".to_owned(), layer(&["cli"], &["core"], None)),
    ])
}

fn crates_of(items: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    items
        .iter()
        .map(|(name, deps)| {
            (
                (*name).to_owned(),
                deps.iter().map(|dep| (*dep).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn an_allowed_dependency_passes() {
    let crates = crates_of(&[("core-a", &[]), ("cli", &["core-a", "anything-external"])]);
    assert!(violations(&fixture(), &crates).is_empty());
}

#[test]
fn the_core_depending_on_an_entry_point_is_refused() {
    let crates = crates_of(&[("core-a", &["cli"]), ("cli", &[])]);
    let found = violations(&fixture(), &crates);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`core-a` (layer `core`) depends on `cli`"));
    assert!(found[0].contains("Fix:"));
}

#[test]
fn an_external_dependency_outside_the_core_list_is_refused() {
    let crates = crates_of(&[("core-a", &["reqwest"]), ("cli", &[])]);
    let found = violations(&fixture(), &crates);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("external crate `reqwest`"));
}

#[test]
fn a_crate_in_no_layer_is_refused() {
    let crates = crates_of(&[("core-a", &[]), ("cli", &[]), ("stray", &[])]);
    let found = violations(&fixture(), &crates);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("crate `stray` is in 0 layers"));
}

/// A dependency as `cargo metadata` reports it: name, kind, target, rename.
type Dep<'a> = (&'a str, Option<&'a str>, Option<&'a str>, Option<&'a str>);

/// One package of `cargo metadata --no-deps`, with only the fields the reader uses.
fn package(name: &str, dependencies: &[Dep]) -> String {
    let quoted = |value: Option<&str>| value.map_or("null".to_owned(), |v| format!("\"{v}\""));
    let list = dependencies
        .iter()
        .map(|(dep, kind, target, rename)| {
            format!(
                r#"{{"name":"{dep}","kind":{},"target":{},"rename":{}}}"#,
                quoted(*kind),
                quoted(*target),
                quoted(*rename)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(r#"{{"name":"{name}","dependencies":[{list}]}}"#)
}

fn metadata(packages: &[String]) -> String {
    format!(r#"{{"packages":[{}]}}"#, packages.join(","))
}

#[test]
fn a_target_specific_dependency_is_refused_like_a_plain_one() {
    let json = metadata(&[
        package("core-a", &[("toml", None, Some("cfg(unix)"), None)]),
        package("cli", &[]),
    ]);
    let found = violations(&fixture(), &dependencies_from_metadata(&json));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`core-a` (layer `core`) depends on the external crate `toml`"));
}

#[test]
fn a_renamed_dependency_is_judged_by_its_package_name() {
    let json = metadata(&[
        package("core-a", &[("cli", None, None, Some("helper"))]),
        package("cli", &[]),
    ]);
    let found = violations(&fixture(), &dependencies_from_metadata(&json));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`core-a` (layer `core`) depends on `cli`"));
}

#[test]
fn a_build_dependency_counts_and_a_dev_dependency_does_not() {
    let json = metadata(&[
        package(
            "core-a",
            &[
                ("cc", Some("build"), None, None),
                ("tempfile", Some("dev"), None, None),
            ],
        ),
        package("cli", &[]),
    ]);
    let found = violations(&fixture(), &dependencies_from_metadata(&json));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("external crate `cc`"));
}
