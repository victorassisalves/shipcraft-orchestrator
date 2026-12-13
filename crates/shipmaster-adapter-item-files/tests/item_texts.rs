//! Item 035, criterion 6: parse committed text by the file loader rules.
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
            "item023-{name}-{}-{stamp}-{}",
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
use shipmaster_core::{Areas, ItemError, ItemSource, ItemTexts};

const P: &str = "docs/items/item-901-readme-word.md";
fn head(extra: &str) -> String {
    format!(
        "# Item 901: Fix a word in the README (0.1 Pilot)\n\nLane: mechanical\n{extra}\n## Change\n\nx\n"
    )
}
#[test] // AC 6
fn text_and_file_loaders_agree_without_accessing_the_configured_folder() {
    let root = Path::new("/nonexistent-035");
    assert!(!root.exists(), "fixture path must not exist");
    let n = ItemFiles::new(root);
    for extra in ["Area: Slots, cli\n", "", "Area: *\n", "Area: Bad Name!\n"] {
        let t = Temp::new("035-texts");
        let text = head(extra);
        t.write(P, &text);
        let result = n.load_text(P, &text);
        assert_eq!(result, ItemFiles::new(&t.root).load("901"), "{extra:?}");
        if extra == "Area: Slots, cli\n" {
            let s = result.unwrap();
            assert_eq!(s.id(), "901");
            assert_eq!(s.path(), Some(P));
            assert_eq!(s.areas(), &Areas::named(&["cli", "slots"]));
        } else if extra == "Area: Bad Name!\n" {
            assert!(matches!(result, Err(ItemError::Unreadable { path, .. }) if path == P));
        }
    }
    let s = n
        .load_text("docs/items/item-77-other.md", &head(""))
        .unwrap();
    assert_eq!(s.id(), "77");
    assert_eq!(s.path(), Some("docs/items/item-77-other.md"));
    assert!(!root.exists());
}
