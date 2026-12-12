//! Item 095: run wiring belongs to the application layer.
use std::path::Path;
fn sources() -> Vec<(String, String)> {
    fn visit(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .components()
                    .map(|part| part.as_os_str().to_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("/");
                out.push((name, std::fs::read_to_string(path).unwrap()));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    visit(&root, &root, &mut out);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(out.iter().any(|(name, _)| name == "main.rs"));
    out
}

#[test]
fn orq_cli_wires_no_run() {
    let mut violations = Vec::new();
    for (name, source) in sources() {
        for (index, line) in source.lines().enumerate() {
            let line = line.split_once("//").map_or(line, |(code, _)| code);
            if [
                "RunState",
                "run_with_fixes_events",
                "run_in_worktree_events",
                "ItemCheckout",
                "RunPorts",
                "FixPorts",
                "WorktreePorts",
                "with_stop(&INTERRUPTED)",
                "with_session_marker",
                "stop_session",
                "end_open_attempt",
                "interrupted_refusal",
                "interrupted_pr_refusal",
                "interrupted_fix_refusal",
                "interrupted_repair_refusal",
                "AgentCli::new().with_item",
                "DraftCli",
                "orq_core::dry_run",
            ]
            .iter()
            .any(|needle| line.contains(needle))
            {
                violations.push(format!("{name}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "run wiring remains in orq-cli:\n{}",
        violations.join("\n")
    );
}
