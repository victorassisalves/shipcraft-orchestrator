#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{ShipcraftPr, ToolError};
use std::fs;
use std::path::PathBuf;
use support::*;
fn fake(c: &Case, end: &str) -> ShipcraftCli {
    let p = c.script(
        "shipcraft",
        &format!(
            r#"printf '%s\n' "$@" > {}
pwd -P > {}
[ "$1" = pr ] && [ "$2" = --title ] && [ "$4" = --body ] && [ "$#" = 5 ] || exit 97
printf '%s\n' "$5" > {}
case "$5" in /*) ;; *) exit 97;; esac
case "$5" in {}/*) exit 97;; esac
[ -f "$5" ] || exit 97
printf 'absolute outside\n' > {}
/bin/cp "$5" {}
{end}
"#,
            quote(&c.root.join("args")),
            quote(&c.root.join("cwd")),
            quote(&c.root.join("body-path")),
            quote(&c.project),
            quote(&c.root.join("place")),
            quote(&c.root.join("body"))
        ),
    );
    ShipcraftCli::with_program(&c.project, &p)
}
fn removed(c: &Case) {
    let p = fs::read_to_string(c.root.join("body-path")).unwrap();
    assert!(!PathBuf::from(p.trim_end()).exists());
}
#[test] // AC 16
fn pr_passes_literal_title_and_external_body_and_removes_it() {
    let c = Case::new("shipcraft-pr");
    let title = "feat: item 002, it's \"quoted\"";
    assert_eq!(fake(&c, "exit 0").pr(title, "Item 002: x\n"), Ok(()));
    let args = fs::read_to_string(c.root.join("args")).unwrap();
    let args: Vec<_> = args.lines().collect();
    assert_eq!(&args[..4], ["pr", "--title", title, "--body"]);
    assert_eq!(args.len(), 5);
    let path = PathBuf::from(args[4]);
    assert!(path.is_absolute());
    assert!(!path.starts_with(&c.project));
    assert_eq!(fs::read(c.root.join("body")).unwrap(), b"Item 002: x\n");
    assert_eq!(
        fs::read_to_string(c.root.join("place")).unwrap(),
        "absolute outside\n"
    );
    assert_eq!(
        fs::read_to_string(c.root.join("cwd")).unwrap(),
        format!("{}\n", c.project.display())
    );
    removed(&c);
}
#[test] // AC 17
fn pr_preserves_refusal_from_either_stream_and_reports_other_ends() {
    for n in 0..5 {
        let c = Case::new(&format!("shipcraft-pr-end-{n}"));
        let refusal = quote(&fixture("shipcraft-pr-refusal.txt"));
        let end = match n {
            0 => format!("printf 'diagnostic\\n'\n/bin/cat {refusal} >&2\nexit 1"),
            1 => format!("/bin/cat {refusal}\nexit 1"),
            2 => "printf boom >&2\nexit 1".into(),
            _ => "exit 97".into(),
        };
        let r = if n == 4 {
            let missing = c.root.join("missing shipcraft");
            let r = ShipcraftCli::with_program(&c.project, &missing).pr("title", "body");
            assert!(
                matches!(&r,Err(ToolError::Missing{program}) if program==missing.to_str().unwrap())
            );
            r
        } else {
            fake(&c, &end).pr("title", "body")
        };
        match n {
            0 | 1 => match r {
                Err(ToolError::Refused(e)) => assert_eq!(
                    e.text(),
                    include_str!("fixtures/shipcraft-pr-refusal.txt").trim_end(),
                    "subcase {n}"
                ),
                r => panic!("subcase {n}: {r:?}"),
            },
            2 | 3 => assert_eq!(
                r,
                Err(ToolError::Failed {
                    what: "shipcraft pr".into(),
                    detail: if n == 2 { "exit 1: boom" } else { "exit 97" }.into()
                }),
                "subcase {n}"
            ),
            _ => {}
        }
        if n != 4 {
            removed(&c);
        }
    }
}
