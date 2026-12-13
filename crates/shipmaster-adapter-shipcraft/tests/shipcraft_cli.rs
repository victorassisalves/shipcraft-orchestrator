use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Temp {
    root: PathBuf,
}
impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item003-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }
    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary project");
    }
}
use std::os::unix::fs::PermissionsExt;
fn quoted(path: &Path) -> String {
    format!("'{}'", path.to_str().unwrap().replace('\'', "'\\''"))
}
fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .canonicalize()
        .unwrap()
}
fn fake(temp: &Temp, stdout: &str, stderr: &str, code: i32) -> PathBuf {
    let program = temp.write("bin/shipcraft", &format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> {}\npwd -P > {}\n/bin/cat {}\n/bin/cat {} >&2\nexit {code}\n", quoted(&temp.root.join("args")), quoted(&temp.root.join("cwd")), quoted(&fixture(stdout)), quoted(&fixture(stderr))));
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    program
}
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{Role, Roles, ShipcraftRead, ToolError};
fn project(temp: &Temp) -> PathBuf {
    let path = temp.root.join("project with spaces");
    fs::create_dir_all(&path).unwrap();
    path
}
fn failed<T: std::fmt::Debug>(result: Result<T, ToolError>, what: &str, details: &[&str]) {
    assert!(
        matches!(&result, Err(ToolError::Failed { what: got, .. }) if got == what),
        "{result:?}"
    );
    if let Err(ToolError::Failed { detail, .. }) = result {
        assert!(!detail.is_empty());
        for expected in details {
            assert!(
                detail.contains(expected),
                "{expected:?} missing in {detail:?}"
            );
        }
    }
}
fn codex() -> Role {
    Role {
        agent: "codex".into(),
        model: Some("gpt-6.1-sol".into()),
        effort: Some("medium".into()),
    }
}
fn claude() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}

#[test] // AC 10
fn live_status_runs_only_status_in_the_project_directory() {
    let temp = Temp::new("live-status");
    let project = project(&temp);
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    let result = ShipcraftCli::with_program(&project, &program).status();
    assert!(result.is_ok(), "{result:?}");
    let status = result.unwrap();
    assert_eq!(status.branch(), "item/002-rounds-and-sha");
    assert!(status.open_locks().is_empty());
    assert_eq!(
        fs::read_to_string(temp.root.join("args")).unwrap(),
        "status\n"
    );
    let cwd = fs::read_to_string(temp.root.join("cwd")).unwrap();
    assert_eq!(
        fs::canonicalize(cwd.trim_end()).unwrap(),
        fs::canonicalize(project).unwrap()
    );
}
#[test] // AC 11: order must not be sorted by the adapter.
fn one_and_two_open_locks_keep_status_order() {
    for (sample, expected) in [
        ("one-lock.txt", vec![".shipcraft/locks/a.json"]),
        (
            "two-locks.txt",
            vec![".shipcraft/locks/b.json", ".shipcraft/locks/a.json"],
        ),
    ] {
        let temp = Temp::new("open-locks");
        let project = project(&temp);
        let program = fake(&temp, sample, "empty.txt", 0);
        let result = ShipcraftCli::with_program(&project, &program).status();
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(result.unwrap().open_locks(), expected);
    }
}
#[test] // AC 12
fn either_missing_required_status_line_is_a_failed_read() {
    for sample in ["no-locks-line.txt", "no-branch-line.txt"] {
        let temp = Temp::new("incomplete-status");
        let project = project(&temp);
        let program = fake(&temp, sample, "empty.txt", 0);
        failed(
            ShipcraftCli::with_program(&project, &program).status(),
            "shipcraft status",
            &[],
        );
    }
}
#[test] // AC 13
fn live_refusal_discards_only_the_stderr_prefix() {
    let temp = Temp::new("refusal");
    let project = project(&temp);
    let program = fake(&temp, "empty.txt", "prefixed-refusal.txt", 1);
    let result = ShipcraftCli::with_program(&project, &program).status();
    assert!(matches!(result, Err(ToolError::Refused(_))), "{result:?}");
    if let Err(ToolError::Refused(refusal)) = result {
        assert_eq!(refusal.by(), "shipcraft");
        assert_eq!(
            refusal.text(),
            include_str!("fixtures/refusal.txt").trim_end_matches('\n')
        );
    }
}
#[test] // AC 14
fn nonrefusal_exits_keep_exit_code_and_stderr_in_detail() {
    for (code, sample, line) in [
        (1, "exit-one.txt", "shipcraft: unexpected failure"),
        (2, "exit-two.txt", "shipcraft: error: sample failure"),
    ] {
        let temp = Temp::new("failed-exit");
        let project = project(&temp);
        let program = fake(&temp, "empty.txt", sample, code);
        failed(
            ShipcraftCli::with_program(&project, &program).status(),
            "shipcraft status",
            &[&code.to_string(), line],
        );
    }
}
#[test] // AC 14
fn nonexistent_explicit_program_is_missing_with_its_path() {
    let temp = Temp::new("missing-program");
    let program = temp.root.join("no such program");
    let project = project(&temp);
    assert_eq!(
        ShipcraftCli::with_program(&project, &program).status(),
        Err(ToolError::Missing {
            program: program.to_str().unwrap().into()
        })
    );
}
#[test] // AC 15
fn live_roles_are_read_from_config_without_running_the_program() {
    let temp = Temp::new("live-roles");
    let project = project(&temp);
    fs::write(
        project.join(".shipcraft.toml"),
        include_str!("fixtures/shipcraft.toml"),
    )
    .unwrap();
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    assert_eq!(
        ShipcraftCli::with_program(&project, &program).roles(),
        Ok(Some(Roles {
            red: Some(codex()),
            green: Some(claude()),
            review: Some(codex())
        }))
    );
    assert!(!temp.root.join("args").exists());
}
#[test] // AC 16: missing config differs from missing roles, no copied review default.
fn absent_config_and_absent_role_keys_are_distinct() {
    let temp = Temp::new("absent-roles");
    let project = project(&temp);
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    let adapter = ShipcraftCli::with_program(&project, &program);
    assert_eq!(adapter.roles(), Ok(None));
    fs::write(project.join(".shipcraft.toml"), "shipcraft_min = '2.95'\n").unwrap();
    assert_eq!(adapter.roles(), Ok(Some(Roles::default())));
    fs::write(project.join(".shipcraft.toml"), "[roles]\nred = { agent = 'codex', model = 'gpt-6.1-sol' }\ngreen = { agent = 'codex', effort = 'medium' }\n").unwrap();
    assert_eq!(
        adapter.roles(),
        Ok(Some(Roles {
            red: Some(Role {
                effort: None,
                ..codex()
            }),
            green: Some(Role {
                model: None,
                ..codex()
            }),
            review: None
        }))
    );
    assert!(!temp.root.join("args").exists());
}
#[test] // AC 16
fn invalid_toml_missing_agent_and_nonrole_values_fail_config_read() {
    for text in [
        "[roles",
        "[roles]\nred = { model = 'x' }\n",
        "[roles]\ngreen = 42\n",
    ] {
        let temp = Temp::new("bad-roles");
        let project = project(&temp);
        fs::write(project.join(".shipcraft.toml"), text).unwrap();
        let program = fake(&temp, "status.txt", "empty.txt", 0);
        failed(
            ShipcraftCli::with_program(&project, &program).roles(),
            ".shipcraft.toml",
            &[],
        );
        assert!(!temp.root.join("args").exists());
    }
}
