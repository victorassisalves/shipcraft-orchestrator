include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/write_set.rs"]
mod write_set;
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
use std::process::{Command, Output};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
fn project(temp: &Temp) -> PathBuf {
    temp.write(
        "project with spaces/.shipcraft.toml",
        include_str!("fixtures/shipcraft.toml"),
    );
    temp.write(
        "project with spaces/docs/items/item-001-state-machine.md",
        include_str!("fixtures/item-001-state-machine.md"),
    );
    temp.write(
        "project with spaces/docs/items/item-002-rounds-and-sha.md",
        include_str!("fixtures/item-002-rounds-and-sha.md"),
    );
    temp.root.join("project with spaces")
}
fn tripwires(temp: &Temp) {
    for name in ["git", "gh", "codex", "claude"] {
        let program = temp.write(
            &format!("bin/{name}"),
            &format!(
                "#!/bin/sh\nprintf '%s\\n' '{name}' >> {}\nexit 3\n",
                quoted(&temp.root.join("ran"))
            ),
        );
        fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
fn invoke_in(temp: &Temp, dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .current_dir(dir)
        .env(
            "PATH",
            std::env::join_paths([
                temp.root.join("bin"),
                PathBuf::from("/usr/bin"),
                PathBuf::from("/bin"),
            ])
            .unwrap(),
        )
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("ORQ_SESSION")
        .env_remove("SHIPMASTER_SESSION");
    write_set::prepare(&mut cmd, &temp.root);
    let snap = write_set::before(&cmd, &temp.root, &["ran"]);
    let out = cmd.output().unwrap();
    snap.after();
    out
}
fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
fn not_shipcraft(project: &str) -> String {
    format!(
        "{me} refused: {project} does not use Shipcraft (no .shipcraft.toml)\nWhy: {me} runs items only in projects that use Shipcraft\nNext: run `shipcraft init` in the project, or name a project that uses Shipcraft\n",
        me = me!()
    )
}
fn refused_without_tools(temp: &Temp, output: &Output) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!temp.root.join("args").exists(), "shipcraft ran");
    assert!(!temp.root.join("ran").exists(), "an external tool ran");
}
fn entries(root: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    names
}

#[test]
fn file_project_absolute_is_not_shipcraft() {
    let temp = Temp::new("absolute");
    fake(&temp, "status.txt", "empty.txt", 0);
    tripwires(&temp);
    let file = temp.write("afile", "");
    let arg = file.to_str().unwrap();
    let output = invoke_in(&temp, &temp.root, &["run", arg, "002", "--dry-run"]);
    refused_without_tools(&temp, &output);
    assert_eq!(text(&output.stderr), not_shipcraft(arg));
}

#[test]
fn file_project_relative_as_typed_with_and_without_dry_run() {
    let temp = Temp::new("relative");
    fake(&temp, "status.txt", "empty.txt", 0);
    tripwires(&temp);
    temp.write("afile", "");
    let before = entries(&temp.root);
    for args in [
        vec!["run", "afile", "002"],
        vec!["run", "afile/", "002", "--dry-run"],
    ] {
        let output = invoke_in(&temp, &temp.root, &args);
        refused_without_tools(&temp, &output);
        assert_eq!(entries(&temp.root), before);
        assert_eq!(text(&output.stderr), not_shipcraft(args[1]));
    }
}

#[test]
fn item_file_as_project_is_not_shipcraft() {
    let temp = Temp::new("item-file");
    fake(&temp, "status.txt", "empty.txt", 0);
    tripwires(&temp);
    let file = project(&temp).join("docs/items/item-002-rounds-and-sha.md");
    let arg = file.to_str().unwrap();
    let output = invoke_in(&temp, &temp.root, &["run", arg, "002", "--dry-run"]);
    refused_without_tools(&temp, &output);
    assert_eq!(text(&output.stderr), not_shipcraft(arg));
}

#[test]
fn symlink_and_subpath_project_is_not_shipcraft() {
    let temp = Temp::new("paths");
    fake(&temp, "status.txt", "empty.txt", 0);
    tripwires(&temp);
    let file = temp.write("afile", "");
    std::os::unix::fs::symlink(file, temp.root.join("alink")).unwrap();
    for arg in ["alink", "afile/sub"] {
        let output = invoke_in(&temp, &temp.root, &["run", arg, "002", "--dry-run"]);
        refused_without_tools(&temp, &output);
        assert_eq!(text(&output.stderr), not_shipcraft(arg));
    }
}

#[test]
fn folder_named_config_stays_config_failed() {
    let temp = Temp::new("config-folder");
    fake(&temp, "status.txt", "empty.txt", 0);
    tripwires(&temp);
    let project = project(&temp);
    fs::remove_file(project.join(".shipcraft.toml")).unwrap();
    fs::create_dir(project.join(".shipcraft.toml")).unwrap();
    let output = invoke_in(
        &temp,
        &temp.root,
        &["run", project.to_str().unwrap(), "002", "--dry-run"],
    );
    refused_without_tools(&temp, &output);
    let lines: Vec<_> = text(&output.stderr).lines().collect();
    assert_eq!(lines.len(), 3, "{output:?}");
    assert_eq!(lines[0], concat!(me!(), " refused: .shipcraft.toml failed"));
    assert!(lines[1].starts_with("Why: cannot read "), "{output:?}");
    assert_eq!(lines[2], "Next: fix .shipcraft.toml and run again");
}
