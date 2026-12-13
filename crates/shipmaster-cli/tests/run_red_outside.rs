include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use support::*;

const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-900-external.md";
const BRANCH: &str = "item/900-external";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";

#[test] // AC 30
fn external_item_symlink_refuses_before_branch_or_agent() {
    let c = Case::new("cli-outside");
    c.init();
    c.write(".shipcraft.toml", include_str!("fixtures/shipcraft.toml"));
    c.write(
        ".shipcraft/briefs/red.md",
        include_str!("fixtures/brief-red.md"),
    );
    c.write(".gitignore", "ignored/\n");
    let outside_dir = c.root.join("outside");
    fs::create_dir_all(&outside_dir).unwrap();
    let target = c.write_at(
        &outside_dir,
        "item-900-external.md",
        "# Item 900: External\nLane: behavior\n## Frozen interface\nfn external();\n",
    );
    fs::create_dir_all(c.project.join("docs/items")).unwrap();
    symlink(&target, c.project.join(ITEM)).unwrap();
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    let head = c.git(&["rev-parse", "HEAD"]);
    let record = |name: &str| {
        format!(
            "printf '%s\\n' \"$@\" >> {}\n",
            quote(&c.root.join(format!("{name}.calls")))
        )
    };
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
  if [ -f '{}' ]; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
*) exit 97 ;;
esac"#,
            record("shipcraft"),
            LOCK,
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt"))
        ),
    );
    for agent in ["codex", "claude"] {
        c.script(agent, &format!("{}exit 97\n", record(agent)));
    }

    let output = c
        .clean_command(Path::new(BIN), &c.project)
        .env("PATH", c.child_path())
        .args(["run", c.project.to_str().unwrap(), "900"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let lines: Vec<_> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 3, "{output:?}");
    assert_eq!(
        lines[0],
        format!(
            "{me} refused: item file {} is outside the project",
            target.canonicalize().unwrap().display(),
            me = me!()
        )
    );
    assert!(lines[1].starts_with("Why: "));
    assert!(lines[2].starts_with("Next: "));
    assert_eq!(c.git(&["branch", "--show-current"]), "main");
    assert_eq!(c.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(
        c.git_at(
            &c.project,
            &[
                "show-ref",
                "--verify",
                "--quiet",
                &format!("refs/heads/{BRANCH}")
            ]
        )
        .status
        .code(),
        Some(1)
    );
    for agent in ["codex", "claude"] {
        assert!(!c.root.join(format!("{agent}.calls")).exists());
    }
}
