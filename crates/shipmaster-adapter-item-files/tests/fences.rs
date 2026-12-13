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

#[test] // AC 25: shorter or different fences do not close the outer example.
fn nested_fences_hide_interface_headings_until_the_outer_fence_closes() {
    let temp = Temp::new("review-fences");
    let files = ItemFiles::new(&temp.root);
    for (opening, closing) in [("````text", "````"), ("~~~~text", "~~~~")] {
        let example = format!(
            "# Item 025: Fence\n{opening}\n```rust\n## Frozen interface\nfn example();\n```\n{closing}\n"
        );
        temp.write("docs/items/item-025-fence.md", &example);
        let item = files.load("025").unwrap();
        assert_eq!(item.interface(), None, "outer fence: {opening}");

        temp.write(
            "docs/items/item-025-fence.md",
            &format!("{example}\n## Frozen interface\nfn real();\n## Next\nnot interface\n"),
        );
        let item = files.load("025").unwrap();
        assert_eq!(item.interface(), Some("fn real();"), "{opening}");
    }
}
