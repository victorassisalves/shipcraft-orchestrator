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
    assert!(out.iter().any(|(name, _)| name == "lib.rs"));
    out
}

#[test]
fn only_run_event_spells_the_typed_lines() {
    let mut violations = Vec::new();
    for (name, source) in sources() {
        if name == "run_event.rs" {
            continue;
        }
        let source = source.replace(r#"strip_prefix("orq: pr #")"#, "");
        for (index, line) in source.lines().enumerate() {
            let typed = [
                r#""orq: branch "#,
                r#""orq: resuming item "#,
                r#""orq: green started: "#,
                r#""orq: shipcraft pr started: "#,
                r#""orq: pr #"#,
                r#""orq: fix started: "#,
                r#""orq: fix committed at "#,
                r#""orq: set aside: "#,
                r#""orq: red repaired: lock "#,
                r#""orq: restored: stash "#,
            ]
            .iter()
            .any(|text| line.contains(text));
            let worktree = line.contains(r#""orq: worktree "#)
                && (line.contains(" created for ") || line.contains(" reused for "));
            if typed || worktree {
                violations.push(format!("{name}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "typed lines outside run_event.rs:\n{}",
        violations.join("\n")
    );
}
