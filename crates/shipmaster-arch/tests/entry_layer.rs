//! Item 097: the final entry boundary and its application re-exports.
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
fn the_entry_layer_depends_on_app_and_support_only() {
    let root = repo_root();
    let blueprint: Table = fs::read_to_string(root.join("architecture/blueprint.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let allowed: BTreeSet<_> = blueprint["layers"]["entry"]["may_depend_on"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert_eq!(allowed, BTreeSet::from(["app", "support"]));
}

#[test]
fn the_entry_layer_holds_no_moved_work() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let sources = sources(&root, layers.get("entry").expect("entry layer"));
    assert!(
        sources
            .iter()
            .any(|(name, _)| name == "crates/shipmaster-cli/src/main.rs")
    );
    let needles = [
        concat!("\"", json_name!(), "-status\""),
        concat!("\"", json_name!(), "-pending\""),
        concat!("\"", json_name!(), "-error\""),
        concat!("\"", json_name!(), "-answer\""),
        concat!("\"", json_name!(), "-report\""),
        "\"ORQ_SESSION\"",
        "fn notify_program",
        "fn notify_refusal",
        "fn queue_refusal",
        "fn item_lock(",
        "fn card_gate_refusal",
        "fn draft_refusal",
        "fn report_json",
        "fn queue_view",
        "fn gather_queue",
        "fn gather_projects",
        "run_session_refusal",
        "queue_session_refusal",
        "pending_answer_session_refusal",
        "interrupted_refusal",
        "interrupted_pr_refusal",
        "interrupted_fix_refusal",
        "interrupted_repair_refusal",
        "pending_view(",
        "report_numbers(",
        "pending_answer(",
        "run_with_fixes_events",
        "run_in_worktree_events",
        "RunState",
        "ItemCheckout",
        "RunPorts",
        "FixPorts",
        "WorktreePorts",
        "DraftCli",
        "AnswerFiles",
        "EvidenceFiles",
        "with_session_marker",
        "stop_session",
        "end_open_attempt",
    ];
    let mut violations = Vec::new();
    for (name, source) in sources {
        for (index, line) in source.lines().enumerate() {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            for needle in needles {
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
        "moved work remains in entry:\n{}",
        violations.join("\n")
    );
}

// Source guards intentionally read text, as the previous entry guards did.
fn statements(source: &str, prefix: &str) -> Vec<String> {
    let code = source
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join(" ");
    let folded = code.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut remaining = folded.as_str();
    let mut found = Vec::new();
    while let Some(start) = remaining.find(prefix) {
        remaining = &remaining[start + prefix.len()..];
        let end = remaining
            .find(';')
            .expect("public declaration ends with semicolon");
        found.push(remaining[..end].trim().to_owned());
        remaining = &remaining[end + 1..];
    }
    found
}

#[test]
fn the_app_layer_re_exports_only_the_seven_core_names() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let sources = sources(&root, layers.get("app").expect("app layer"));
    assert!(
        sources
            .iter()
            .any(|(name, _)| name == "crates/shipmaster-app/src/lib.rs")
    );
    let expected = BTreeSet::from([
        "PendingChoice",
        "QueueStop",
        "Refusal",
        "RefusalCode",
        "RunEvent",
        "merge_wait_minutes",
        "refusal_arg",
    ]);
    let mut core_exports = Vec::new();
    for (name, source) in sources {
        for statement in statements(&source, "pub use ") {
            assert!(
                !statement.contains("shipmaster_adapter_")
                    && !statement.contains('*')
                    && !statement.contains(" as "),
                "{name}: forbidden pub use {statement};"
            );
            if statement.contains("shipmaster_core") {
                core_exports.push(format!("{name}: pub use {statement};"));
                let path = statement.strip_prefix("::").unwrap_or(&statement);
                let names = path
                    .strip_prefix("shipmaster_core::")
                    .and_then(|tail| tail.trim().strip_prefix('{'))
                    .and_then(|tail| tail.trim().strip_suffix('}'))
                    .unwrap_or_else(|| {
                        panic!("{name}: expected grouped core re-export: pub use {statement};")
                    });
                let actual: Vec<_> = names
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .collect();
                assert_eq!(actual.len(), expected.len(), "{name}: pub use {statement};");
                assert_eq!(
                    actual.into_iter().collect::<BTreeSet<_>>(),
                    expected,
                    "{name}: pub use {statement};"
                );
            }
        }
        for statement in statements(&source, "pub type ") {
            assert!(
                !statement.contains("shipmaster_core")
                    && !statement.contains("shipmaster_adapter_"),
                "{name}: forbidden pub type {statement};"
            );
        }
    }
    assert_eq!(
        core_exports.len(),
        1,
        "expected exactly one core re-export: {core_exports:?}"
    );
}
