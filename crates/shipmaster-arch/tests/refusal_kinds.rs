//! Item 093: product sites use typed refusal codes.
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).unwrap() {
        let src = entry.unwrap().path().join("src");
        if src.is_dir() {
            visit(&root, &src, &mut out);
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(
        out.iter()
            .any(|(name, _)| name == "crates/shipmaster-core/src/lib.rs")
    );
    out
}

#[test]
fn product_code_gives_a_kind_not_a_name() {
    let mut violations = Vec::new();
    let mut definitions = Vec::new();
    for (name, source) in sources() {
        for (index, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            let location = format!("{name}:{}: {}", index + 1, code.trim());
            if code.contains(".with_code(") {
                violations.push(location.clone());
            }
            if code.contains("pub fn with_code(") {
                definitions.push(location);
            }
        }
    }
    assert_eq!(
        definitions.len(),
        1,
        "with_code definitions: {definitions:?}"
    );
    assert!(
        violations.is_empty(),
        "product sites still give names:\n{}",
        violations.join("\n")
    );
}
