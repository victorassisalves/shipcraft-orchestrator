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
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::ItemSource;
#[test] // AC 14
fn all_load_forms_share_a_canonical_project_relative_path() {
    let temp = Temp::new("006-path");
    let path = "docs/items/item-002-rounds-and-sha.md";
    let absolute = temp.write(path, include_str!("fixtures/item-002-rounds-and-sha.md"));
    let files = ItemFiles::new(&temp.root);
    for input in [
        "002",
        path,
        "./docs/items/item-002-rounds-and-sha.md",
        absolute.to_str().unwrap(),
    ] {
        let item = files.load(input).unwrap();
        assert_eq!(item.path(), Some(path), "load {input}");
    }
    assert_eq!(
        ItemFiles::new(&temp.root.join("."))
            .load("002")
            .unwrap()
            .path(),
        Some(path)
    );
}
