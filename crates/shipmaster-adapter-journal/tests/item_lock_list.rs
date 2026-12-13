//! Item 030: held item listing through real OS locks.
use shipmaster_adapter_journal::ItemLockFiles;
use shipmaster_core::{Areas, ItemLockList, ItemLockTake, ItemLocks, Timestamp, ToolError};
use std::fs::{self, OpenOptions};
use std::path::Path;
#[test] // 14
fn held_list_is_sorted_filters_invalid_names_and_never_creates_a_missing_folder() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "item-list-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let _cleanup = Cleanup(root.clone());
    let folder = root.join("q.toml.orq");
    let locks = ItemLockFiles::new(&folder);
    assert_eq!(locks.held_items(), Ok(vec![]));
    assert!(!folder.exists());
    fs::create_dir_all(folder.join("items")).unwrap();
    assert_eq!(locks.held_items(), Ok(vec![]));
    let take = |p, i| match ItemLockFiles::new(&folder)
        .take(
            p,
            i,
            &Areas::whole(),
            Timestamp::from_unix_millis(1796565787120),
        )
        .unwrap()
    {
        ItemLockTake::Taken(g) => g,
        e => panic!("{e:?}"),
    };
    let a = take("p1", "901");
    let b = take("my-proj", "77");
    drop(take("p1", "902"));
    let mut invalid = vec![];
    for name in ["bad.lock", "p1-903.txt", "P1-904.lock", "p1-.lock"] {
        let path = folder.join("items").join(name);
        fs::write(&path, "garbage").unwrap();
        let f = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        f.try_lock().unwrap();
        invalid.push(f);
    }
    assert_eq!(
        locks.held_items(),
        Ok(vec![
            ("my-proj".into(), "77".into()),
            ("p1".into(), "901".into())
        ])
    );
    drop((a, b));
    assert_eq!(locks.held_items(), Ok(vec![]));
    let bad = folder.join("items/p1-905.lock");
    fs::create_dir(&bad).unwrap();
    assert_eq!(
        locks.held_items(),
        Err(ToolError::Failed {
            what: "item lock".into(),
            detail: format!("cannot read {}: not a regular file", bad.display())
        })
    );
    assert_eq!(
        ItemLockFiles::new(Path::new("rel")).held_items(),
        Err(ToolError::Failed {
            what: "item lock".into(),
            detail: "item lock folder rel is not absolute".into()
        })
    );
}
