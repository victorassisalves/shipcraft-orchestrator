use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::ItemSource;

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
            "item006-{name}-{}-{stamp}-{}",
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
        fs::remove_dir_all(&self.root).expect("remove only this test's temporary folder");
    }
}

#[test] // AC 29
fn symlink_targets_outside_are_absolute_and_inside_stay_project_relative() {
    let temp = Temp::new("outside-path");
    let project = temp.root.join("project with spaces");
    fs::create_dir_all(project.join("docs/items")).unwrap();
    let outside = temp.write(
        "outside/item-900-external.md",
        "# Item 900: External\nLane: behavior\n## Frozen interface\nfn external();\n",
    );
    let inside = temp.write(
        "project with spaces/notes/item-901-inside.md",
        "# Item 901: Inside\nLane: behavior\n## Frozen interface\nfn inside();\n",
    );
    let alias = "docs/items/item-900-external.md";
    symlink(&outside, project.join(alias)).unwrap();
    symlink(&inside, project.join("docs/items/item-901-inside.md")).unwrap();
    let files = ItemFiles::new(&project);

    // A target inside the project keeps criterion 14's relative-path rule.
    assert_eq!(
        files.load("901").unwrap().path(),
        Some("notes/item-901-inside.md")
    );
    let canonical_target = outside.canonicalize().unwrap();
    assert!(canonical_target.is_absolute());
    for input in ["900", alias] {
        assert_eq!(
            files.load(input).unwrap().path(),
            Some(canonical_target.to_str().unwrap()),
            "load {input}: the external target must not retain its relative alias"
        );
    }
}
