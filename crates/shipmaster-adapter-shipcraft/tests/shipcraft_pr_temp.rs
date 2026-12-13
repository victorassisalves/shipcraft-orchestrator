#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{ShipcraftPr, ToolError};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use support::*;

fn entries(dir: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    names
}

fn fake(c: &Case) -> ShipcraftCli {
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
exit 0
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

#[test] // AC 23
fn pr_temp_dir_refuses_canonical_project_paths_and_accepts_external_paths() {
    for subcase in ["sub", "project", "link", "outside", "link-out"] {
        let c = Case::new(&format!("pr-temp-{subcase}"));
        let sub = c.project.join("sub");
        let outside = c.root.join("outside");
        fs::create_dir(&sub).unwrap();
        fs::create_dir(&outside).unwrap();
        symlink(&sub, c.root.join("link")).unwrap();
        symlink(&outside, c.root.join("link-out")).unwrap();
        let base = match subcase {
            "sub" => sub.clone(),
            "project" => c.project.clone(),
            name => c.root.join(name),
        };
        let project_before = entries(&c.project);
        let sub_before = entries(&sub);
        let result = fake(&c).with_temp_dir(&base).pr("feat: x", "Item 002: x\n");
        if matches!(subcase, "sub" | "project" | "link") {
            assert_eq!(
                result,
                Err(ToolError::Failed {
                    what: "shipcraft pr".into(),
                    detail: format!(
                        "the temporary folder {} is inside the project {}; set TMPDIR to a folder outside it",
                        base.canonicalize().unwrap().display(),
                        c.project.canonicalize().unwrap().display()
                    ),
                }),
                "{subcase}"
            );
            assert!(!c.root.join("args").exists(), "{subcase}: fake ran");
            assert_eq!(entries(&c.project), project_before, "{subcase}: project");
            assert_eq!(entries(&sub), sub_before, "{subcase}: sub");
            assert!(entries(&sub).is_empty(), "{subcase}: sub stays empty");
        } else {
            assert_eq!(result, Ok(()), "{subcase}");
            let recorded = fs::read_to_string(c.root.join("body-path")).unwrap();
            let body = PathBuf::from(recorded.trim_end());
            assert!(body.is_absolute(), "{subcase}: absolute body path");
            assert!(
                body.starts_with(outside.canonicalize().unwrap()),
                "{subcase}: canonical external base: {body:?}"
            );
            assert!(
                !body.components().any(|part| part.as_os_str() == "link-out"),
                "{subcase}: symlink component: {body:?}"
            );
            assert_eq!(
                fs::read(c.root.join("body")).unwrap(),
                b"Item 002: x\n",
                "{subcase}: body bytes"
            );
            assert!(!body.exists(), "{subcase}: body removed");
            assert!(entries(&outside).is_empty(), "{subcase}: base empty");
        }
    }
}
