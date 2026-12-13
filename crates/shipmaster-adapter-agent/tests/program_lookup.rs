include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, SessionEnd, ToolError};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use support::*;

fn marker(root: &Path, path: &Path, label: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(
            "#!/bin/sh\nprintf '%s\\n' '{label}' >> {}\nprintf '%s' \"$PATH\" > {}\nexit 0\n",
            quote(&root.join("ran")),
            quote(&root.join("path")),
        ),
    )
    .unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn ran(root: &Path) -> String {
    match fs::read_to_string(root.join("ran")) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("cannot read marker: {error}"),
    }
}

fn go(runner: AgentCli, agent: &str, project: &Path) -> Result<SessionEnd, ToolError> {
    runner.run(&request(
        &role(agent, None, None),
        Phase::Red,
        project,
        PROMPT,
        20,
    ))
}

fn missing_interp(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "#!/nonexistent/interp\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn case_root() -> Option<PathBuf> {
    std::env::var_os("ORQ_ITEM058_CHILD")
        .map(|_| PathBuf::from(std::env::var_os("ORQ_ITEM058_CASE").unwrap()))
}

fn child(name: &str, root: &Path, cwd: &Path, path: Option<&str>) {
    let path = match path {
        Some(path) => path.to_owned(),
        None => {
            for agent in ["codex", "claude", "orq-058-agent"] {
                marker(root, &root.join("decoy").join(agent), "DECOY");
            }
            root.join("decoy").display().to_string()
        }
    };
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("ORQ_ITEM058_CHILD", "1")
        .env("ORQ_ITEM058_CASE", root)
        .env("PATH", path)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success(), "child failed: {output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "the exact child test must actually run: {output:?}"
    );
    assert!(
        !ran(root).contains("DECOY"),
        "{me} searched its own PATH",
        me = me!()
    );
}

#[test]
fn relative_program_runs_from_orq_working_directory() {
    if let Some(root) = case_root() {
        end(go(
            AgentCli::with_programs(Path::new("bin/codex"), Path::new("bin/codex"))
                .with_environment(&[("PATH", "/usr/bin:/bin")]),
            "codex",
            &root.join("project with spaces"),
        ));
        return;
    }
    let c = Case::new("058-relative-program");
    let orq = c.root.join("orq");
    marker(&c.root, &orq.join("bin/codex"), "ORQ");
    marker(&c.root, &c.project.join("bin/codex"), "WORKTREE");
    child(
        "relative_program_runs_from_orq_working_directory",
        &c.root,
        &orq,
        None,
    );
    assert_eq!(ran(&c.root), "ORQ\n");
}

#[test]
fn relative_program_only_beside_orq_is_found_and_missing_is_absolute() {
    if let Some(root) = case_root() {
        let project = root.join("project with spaces");
        end(go(
            AgentCli::with_programs(Path::new("bin/codex"), Path::new("bin/codex"))
                .with_environment(&[("PATH", "/usr/bin:/bin")]),
            "codex",
            &project,
        ));
        assert_eq!(
            go(
                AgentCli::with_programs(Path::new("nope/codex"), Path::new("nope/codex"))
                    .with_environment(&[("PATH", "/usr/bin:/bin")]),
                "codex",
                &project,
            ),
            Err(ToolError::Missing {
                program: root.join("orq/nope/codex").display().to_string()
            })
        );
        return;
    }
    let c = Case::new("058-relative-only-orq");
    let orq = c.root.join("orq");
    marker(&c.root, &orq.join("bin/codex"), "ORQ");
    marker(&c.root, &c.project.join("nope/codex"), "WORKTREE");
    child(
        "relative_program_only_beside_orq_is_found_and_missing_is_absolute",
        &c.root,
        &orq,
        None,
    );
    assert_eq!(ran(&c.root), "ORQ\n");
}

#[test]
fn relative_path_entry_is_skipped_on_the_production_path() {
    if let Some(root) = case_root() {
        end(go(
            AgentCli::new(),
            "codex",
            &root.join("project with spaces"),
        ));
        return;
    }
    let c = Case::new("058-relative-path");
    let orq = c.root.join("orq");
    marker(&c.root, &orq.join("bin/codex"), "ORQ");
    marker(&c.root, &c.project.join("bin/codex"), "WORKTREE");
    marker(&c.root, &c.root.join("abs/codex"), "ABS");
    let path = format!("bin:{}", c.root.join("abs").display());
    child(
        "relative_path_entry_is_skipped_on_the_production_path",
        &c.root,
        &orq,
        Some(&path),
    );
    assert_eq!(ran(&c.root), "ABS\n");
    assert_eq!(fs::read_to_string(c.root.join("path")).unwrap(), path);
}

#[test]
fn empty_and_dot_path_entries_are_skipped() {
    if let Some(root) = case_root() {
        let project = root.join("project with spaces");
        let abs = root.join("abs");
        for path in [
            format!(":{}", abs.display()),
            format!(".:{}", abs.display()),
        ] {
            if root.join("ran").exists() {
                fs::remove_file(root.join("ran")).unwrap();
            }
            end(go(
                AgentCli::new().with_environment(&[("PATH", &path)]),
                "codex",
                &project,
            ));
            assert_eq!(ran(&root), "ABS\n");
        }
        fs::remove_file(root.join("ran")).unwrap();
        for path in ["", "."] {
            assert_eq!(
                go(
                    AgentCli::new().with_environment(&[("PATH", path)]),
                    "codex",
                    &project
                ),
                Err(ToolError::Missing {
                    program: "codex".into()
                })
            );
        }
        assert_eq!(ran(&root), "");
        return;
    }
    let c = Case::new("058-empty-dot-path");
    let orq = c.root.join("orq");
    marker(&c.root, &orq.join("codex"), "ORQ");
    marker(&c.root, &c.project.join("codex"), "WORKTREE");
    marker(&c.root, &c.root.join("abs/codex"), "ABS");
    child(
        "empty_and_dot_path_entries_are_skipped",
        &c.root,
        &orq,
        None,
    );
}

#[test]
fn entries_that_cannot_run_are_passed_over_then_fail_by_path() {
    if let Some(root) = case_root() {
        let project = root.join("project with spaces");
        let nx = root.join("nx");
        let dd = root.join("dd");
        let path = format!(
            "{}:{}:{}",
            nx.display(),
            dd.display(),
            root.join("abs").display()
        );
        end(go(
            AgentCli::new().with_environment(&[("PATH", &path)]),
            "codex",
            &project,
        ));
        assert_eq!(ran(&root), "ABS\n");
        for (first, second) in [(&nx, &dd), (&dd, &nx)] {
            let path = format!("{}:{}", first.display(), second.display());
            assert_eq!(
                go(
                    AgentCli::new().with_environment(&[("PATH", &path)]),
                    "codex",
                    &project
                ),
                Err(ToolError::Failed {
                    what: "codex session".into(),
                    detail: format!(
                        "cannot start {}: Permission denied (os error 13)",
                        first.join("codex").display()
                    ),
                })
            );
        }
        return;
    }
    let c = Case::new("058-lookup-order");
    marker(&c.root, &c.root.join("abs/codex"), "ABS");
    fs::create_dir_all(c.root.join("nx")).unwrap();
    let nx = c.root.join("nx/codex");
    fs::write(&nx, "#!/bin/sh\n").unwrap();
    fs::set_permissions(&nx, fs::Permissions::from_mode(0o644)).unwrap();
    fs::create_dir_all(c.root.join("dd/codex")).unwrap();
    child(
        "entries_that_cannot_run_are_passed_over_then_fail_by_path",
        &c.root,
        &c.root,
        None,
    );
}

#[test]
fn a_bare_name_on_no_path_entry_is_missing_by_name() {
    if let Some(root) = case_root() {
        let project = root.join("project with spaces");
        let path = root.join("none").display().to_string();
        assert_eq!(
            go(
                AgentCli::new().with_environment(&[("PATH", &path)]),
                "codex",
                &project
            ),
            Err(ToolError::Missing {
                program: "codex".into()
            })
        );
        assert_eq!(
            go(
                AgentCli::with_programs(Path::new("orq-058-agent"), Path::new("orq-058-agent"))
                    .with_environment(&[("KEEP", "1")]),
                "codex",
                &project,
            ),
            Err(ToolError::Missing {
                program: "orq-058-agent".into()
            })
        );
        assert_eq!(ran(&root), "");
        return;
    }
    let c = Case::new("058-missing-name");
    child(
        "a_bare_name_on_no_path_entry_is_missing_by_name",
        &c.root,
        &c.root,
        None,
    );
}

#[test]
fn missing_interpreter_is_failed_not_missing() {
    let c = Case::new("058-missing-interpreter");
    let program = c.root.join("bad/prog");
    missing_interp(&program);
    for agent in ["codex", "claude"] {
        assert_eq!(
            go(
                AgentCli::with_programs(&program, &program)
                    .with_environment(&[("PATH", "/usr/bin:/bin")]),
                agent,
                &c.project
            ),
            Err(ToolError::Failed {
                what: format!("{agent} session"),
                detail: format!(
                    "cannot start {}: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing",
                    program.display()
                ),
            })
        );
    }
}

#[test]
fn missing_interpreter_found_on_path_is_failed() {
    if let Some(root) = case_root() {
        let path = root.join("bad").display().to_string();
        for runner in [
            AgentCli::new(),
            AgentCli::with_programs(Path::new("codex"), Path::new("codex")),
        ] {
            assert_eq!(
                go(
                    runner.with_environment(&[("PATH", &path)]),
                    "codex",
                    &root.join("project with spaces")
                ),
                Err(ToolError::Failed {
                    what: "codex session".into(),
                    detail: format!(
                        "cannot start {}: No such file or directory (os error 2); the file exists, so its #! interpreter or its loader may be missing",
                        root.join("bad/codex").display()
                    ),
                })
            );
        }
        return;
    }
    let c = Case::new("058-path-missing-interpreter");
    missing_interp(&c.root.join("bad/codex"));
    child(
        "missing_interpreter_found_on_path_is_failed",
        &c.root,
        &c.root,
        None,
    );
}

#[test]
fn dangling_symlink_program_stays_missing() {
    let c = Case::new("058-dangling-symlink");
    let program = c.root.join("dang");
    symlink(c.root.join("nothing"), &program).unwrap();
    assert_eq!(
        go(
            AgentCli::with_programs(&program, &program)
                .with_environment(&[("PATH", "/usr/bin:/bin")]),
            "codex",
            &c.project
        ),
        Err(ToolError::Missing {
            program: program.display().to_string()
        })
    );
}
