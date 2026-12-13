use shipmaster_core::{SlotGuard, SlotKind, Slots};
use std::path::Path;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[test]
fn slot_types_keep_arguments_and_release_exactly_once_on_drop() {
    fn send<T: Send>() {}
    send::<SlotGuard>();
    let _: Option<&dyn Slots> = None;
    assert_eq!(SlotKind::Session.name(), "session");
    assert_eq!(SlotKind::Runner.name(), "runner");
    for (kind, index) in [(SlotKind::Runner, 2), (SlotKind::Session, 1)] {
        let count = Arc::new(AtomicUsize::new(0));
        let release_count = count.clone();
        let path = Path::new("/q.toml.orq/runner-2.lock");
        let guard = SlotGuard::new(
            kind,
            index,
            path,
            Box::new(move || {
                release_count.fetch_add(1, Ordering::SeqCst);
            }),
        );
        assert_eq!(guard.kind(), kind);
        assert_eq!(guard.index(), index);
        assert_eq!(guard.path(), path);
        let debug = format!("{guard:?}");
        assert!(debug.starts_with("SlotGuard"));
        assert!(debug.contains(&format!("kind: {kind:?}")));
        assert!(debug.contains(&format!("index: {index}")));
        assert!(debug.contains("/q.toml.orq/runner-2.lock"));
        assert_eq!(count.load(Ordering::SeqCst), 0);
        drop(guard);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
}
