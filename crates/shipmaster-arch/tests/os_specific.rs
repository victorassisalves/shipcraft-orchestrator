//! OS-specific source guardrails on fixtures, with the real workspace as a control.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use shipmaster_arch::os_specific_violations;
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

fn os(path: &str, what: &str) -> String {
    format!(
        "`{path}` uses `{what}`, which only the support layer may use (ADR-011). \
         Fix: call shipmaster-platform, or add the operation there behind cfg(unix) and cfg(not(unix))."
    )
}

const PORTABLE: &str = "//! Calls /bin/kill through shipmaster-platform, never std::os or libc.\nfn h(e: &str) -> String {\n    format!(\"cannot run /bin/kill: {e}\") // \"/bin/sh\"\n}\nfn os(oslibc: u8, my_libc: u8) -> u8 { oslibc + my_libc }\nuse std::ops::Range;\nuse std::path::Path;\n";

#[test]
fn os_specific_code_outside_the_support_layer_is_refused() {
    let a = "crates/x/src/a.rs";
    let b = "crates/x/src/b.rs";
    let found = os_specific_violations(&[
        (
            a,
            "use std::os::unix::fs::PermissionsExt;\nfn f() {\n    let _ = libc::O_NOFOLLOW;\n    std::process::Command::new(\"/bin/kill\");\n    let _ = std::fs::canonicalize(\"/tmp\");\n}\n",
        ),
        (
            b,
            "use std::{fs, os::unix::process::CommandExt};\nfn g() { let _ = \"/tmp/x\"; }\n",
        ),
        ("crates/x/src/c.rs", PORTABLE),
    ]);
    assert_eq!(
        found,
        vec![
            os(a, "std::os"),
            os(a, "libc"),
            os(a, "\"/bin/"),
            os(a, "\"/tmp"),
            os(b, "std::os"),
            os(b, "\"/tmp"),
        ]
    );
}

#[test]
fn portable_code_passes() {
    assert!(os_specific_violations(&[("crates/x/src/c.rs", PORTABLE)]).is_empty());
}

#[test]
fn only_the_support_layer_holds_os_specific_code() {
    let root = repo_root();
    let crates: BTreeSet<_> = layer_crates(&root)
        .into_iter()
        .filter(|(name, _)| name != "support" && name != "tooling")
        .flat_map(|(_, crates)| crates)
        .collect();
    assert!(
        crates.len() >= 9,
        "expected at least 9 product crates outside support"
    );
    let sources = sources(&root, &crates);
    assert!(
        sources.len() > 40,
        "expected more than 40 product source files outside support"
    );
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let found = os_specific_violations(&borrowed);
    assert!(
        found.is_empty(),
        "OS-specific code outside the support layer:\n- {}",
        found.join("\n- ")
    );
}
