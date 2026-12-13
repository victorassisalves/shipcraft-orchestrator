include!("fixtures/me.rs");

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
fn orq_cli_keeps_only_the_signal_flags_in_statics() {
    let mut violations = Vec::new();
    for (name, source) in sources() {
        for (index, line) in source.lines().enumerate() {
            let line = line.trim_start();
            let line = line
                .strip_prefix("pub(crate) ")
                .or_else(|| line.strip_prefix("pub "))
                .unwrap_or(line);
            if let Some(rest) = line
                .strip_prefix("static mut ")
                .or_else(|| line.strip_prefix("static "))
            {
                let field = rest.split_once(':').expect("static name and type").0.trim();
                if !["INTERRUPTED", "EXIT", "QUEUE_FIRST", "QUEUE_ARMED"].contains(&field) {
                    violations.push(format!("{name}:{}: static {field}", index + 1));
                }
            }
            for forbidden in [
                "thread_local!",
                "OnceLock",
                "LazyLock",
                "OnceCell",
                "lazy_static",
            ] {
                if line.contains(forbidden) {
                    violations.push(format!("{name}:{}: {forbidden}", index + 1));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "run-state storage remains:\n{}",
        violations.join("\n")
    );
}
#[test]
fn orq_cli_reads_no_progress_line_back() {
    let mut violations = Vec::new();
    for (name, source) in sources() {
        let source = source.replace(concat!(r#"strip_prefix(""#, me!(), r#": usage: ")"#), "");
        for (index, line) in source.lines().enumerate() {
            if [
                concat!(r#"strip_prefix(""#, me!(), r#": "#),
                concat!(r#"starts_with(""#, me!(), r#": "#),
                concat!(r#"starts_with(&format!(""#, me!(), r#": "#),
            ]
            .iter()
            .any(|text| line.contains(text))
            {
                violations.push(format!("{name}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "progress parsing remains:\n{}",
        violations.join("\n")
    );
}
