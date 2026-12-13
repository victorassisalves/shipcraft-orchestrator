use std::fs;
use std::path::Path;

#[test]
fn windows_core_job_runs_the_core_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    assert!(
        root.join("Cargo.toml").is_file(),
        "repository root not found (stale test binary? cargo clean -p shipmaster-arch)"
    );
    let workflow =
        fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("CI workflow must exist");
    let mut lines = workflow.lines();
    assert!(
        lines.any(|line| line == "  windows-core:"),
        "windows-core job must exist"
    );
    let job: Vec<_> = lines
        .take_while(|line| {
            !line.starts_with("  ") || line.as_bytes().get(2).is_none_or(|byte| *byte == b' ')
        })
        .collect();
    assert!(
        job.iter()
            .any(|line| line.trim() == "run: cargo test -p shipmaster-core --locked"),
        "windows-core must run cargo test -p shipmaster-core --locked"
    );
    assert!(
        !job.iter().any(|line| line.contains("continue-on-error")),
        "windows-core must gate on failures"
    );
}
