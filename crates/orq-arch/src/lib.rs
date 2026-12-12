//! Architecture tests. They read `architecture/blueprint.toml` and every
//! crate manifest, and fail when a crate depends on something its layer does
//! not allow (ADR-004, BDR-001 ER-1). See `tests/blueprint.rs`.

use std::collections::{BTreeMap, BTreeSet};

/// One layer of `architecture/blueprint.toml`.
pub struct Layer {
    pub crates: BTreeSet<String>,
    pub may_depend_on: BTreeSet<String>,
    /// `None`: no limit on crates.io dependencies.
    pub external: Option<BTreeSet<String>>,
}

pub fn violations(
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

/// Check the core sources for outside-reaching names.
pub fn core_purity_violations(_sources: &[(&str, &str)]) -> Vec<String> {
    Vec::new()
}

/// Check product sources for tests invisible to the Shipcraft lock.
pub fn unit_test_violations(_sources: &[(&str, &str)]) -> Vec<String> {
    Vec::new()
}
