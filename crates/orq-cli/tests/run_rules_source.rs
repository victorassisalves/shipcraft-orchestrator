//! Item 093: safety rules belong to the application layer.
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
fn orq_cli_holds_no_safety_rule() {
    let mut violations = Vec::new();
    for (name, source) in sources() {
        for (index, line) in source.lines().enumerate() {
            if [
                "fn notify_program",
                "fn notify_refusal",
                "fn queue_refusal",
                "fn item_lock(",
                "fn card_gate_refusal",
                "fn draft_refusal",
                "run_session_refusal",
                "queue_session_refusal",
                "pending_answer_session_refusal",
                "var_os(SESSION_MARKER)",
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
        "safety rules remain in orq-cli:\n{}",
        violations.join("\n")
    );
}
