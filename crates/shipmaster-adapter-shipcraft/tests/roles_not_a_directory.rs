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
            "item056-{name}-{}-{stamp}-{}",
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
use shipmaster_core::{ShipcraftRead, ToolError};
use std::os::unix::fs::symlink;

#[test]
fn regular_file_project_has_no_config() {
    let temp = Temp::new("file");
    let project = temp.write("afile", "");
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    let result = ShipcraftCli::with_program(&project, &program).roles();
    assert!(!temp.root.join("args").exists());
    assert_eq!(result, Ok(None));
}

#[test]
fn symlink_and_subpath_projects_have_no_config() {
    let temp = Temp::new("paths");
    let file = temp.write("afile", "");
    let link = temp.root.join("alink");
    symlink(&file, &link).unwrap();
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    for project in [link, file.join("sub")] {
        let result = ShipcraftCli::with_program(&project, &program).roles();
        assert!(!temp.root.join("args").exists());
        assert_eq!(result, Ok(None), "{}", project.display());
    }
}

#[test]
fn config_symlink_through_a_file_has_no_config() {
    let temp = Temp::new("config-link");
    let file = temp.write("afile", "");
    let project = temp.root.join("viafile");
    fs::create_dir(&project).unwrap();
    symlink(file.join("x"), project.join(".shipcraft.toml")).unwrap();
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    let result = ShipcraftCli::with_program(&project, &program).roles();
    assert!(!temp.root.join("args").exists());
    assert_eq!(result, Ok(None));
}

#[test]
fn other_read_errors_stay_failed() {
    let temp = Temp::new("read-errors");
    let directory = temp.root.join("dirtoml");
    fs::create_dir_all(directory.join(".shipcraft.toml")).unwrap();
    let loopy = temp.root.join("loopy");
    fs::create_dir(&loopy).unwrap();
    symlink(".shipcraft.toml", loopy.join(".shipcraft.toml")).unwrap();
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    for project in [directory, loopy] {
        let result = ShipcraftCli::with_program(&project, &program).roles();
        assert!(!temp.root.join("args").exists());
        match result {
            Err(ToolError::Failed { what, detail }) => {
                assert_eq!(what, ".shipcraft.toml");
                assert!(
                    detail.starts_with(&format!(
                        "cannot read {}",
                        project.join(".shipcraft.toml").display()
                    )),
                    "{detail}"
                );
            }
            other => panic!("expected config read failure, got {other:?}"),
        }
    }
}

#[test]
fn missing_path_and_empty_folder_have_no_config() {
    let temp = Temp::new("missing");
    let empty = temp.root.join("emptydir");
    fs::create_dir(&empty).unwrap();
    let program = fake(&temp, "status.txt", "empty.txt", 0);
    for project in [temp.root.join("nodir"), empty] {
        let result = ShipcraftCli::with_program(&project, &program).roles();
        assert!(!temp.root.join("args").exists());
        assert_eq!(result, Ok(None));
    }
}
