#![allow(dead_code)]
//! Item 035, criteria 1–4: start commit selection and fail-closed port ordering.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type Log = Arc<Mutex<Vec<String>>>;
const PATH: &str = "docs/items/item-901-w.md";
const BR: &str = "item/901-w";
fn spec_at(path: &str, areas: Areas) -> ItemSpec {
    ItemSpec::new(
        "901",
        "Fix a word in the README (0.1 Pilot)",
        Lane::Mechanical,
        None,
    )
    .with_path(path)
    .with_areas(areas)
}
fn spec(areas: Areas) -> ItemSpec {
    spec_at(PATH, areas)
}
fn failed(what: &str, detail: &str) -> ToolError {
    ToolError::Failed {
        what: what.into(),
        detail: detail.into(),
    }
}
struct FakeItems {
    log: Log,
    answer: Result<ItemSpec, ItemError>,
}
impl ItemSource for FakeItems {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        self.log.lock().unwrap().push(format!("load {item}"));
        self.answer.clone()
    }
}
struct FakeVcs {
    log: Log,
    current: Option<Result<String, ToolError>>,
    exists: Option<Result<bool, ToolError>>,
}
impl VcsRead for FakeVcs {
    fn current_branch(&self) -> Result<String, ToolError> {
        self.log.lock().unwrap().push("current".into());
        self.current.clone().expect("unexpected current_branch")
    }
    fn branch_exists(&self, name: &str) -> Result<bool, ToolError> {
        self.log.lock().unwrap().push(format!("exists {name}"));
        self.exists.clone().expect("unexpected branch_exists")
    }
    fn root(&self) -> Result<PathBuf, ToolError> {
        panic!("unexpected root")
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        panic!("unexpected changed_paths")
    }
    fn changed_since(&self, _base: &str) -> Result<Vec<String>, ToolError> {
        panic!("unexpected changed_since")
    }
    fn is_committed(&self, _path: &str) -> Result<bool, ToolError> {
        panic!("unexpected is_committed")
    }
}
struct FakeFiles {
    log: Log,
    answer: Option<Result<String, ToolError>>,
}
impl BranchFiles for FakeFiles {
    fn file_at(&self, branch: &str, path: &str) -> Result<String, ToolError> {
        self.log
            .lock()
            .unwrap()
            .push(format!("file {branch} {path}"));
        self.answer.clone().expect("unexpected file_at")
    }
}
struct FakeTexts {
    log: Log,
    answer: Option<Result<ItemSpec, ItemError>>,
}
impl ItemTexts for FakeTexts {
    fn load_text(&self, path: &str, text: &str) -> Result<ItemSpec, ItemError> {
        self.log.lock().unwrap().push(format!("text {path} {text}"));
        self.answer.clone().expect("unexpected load_text")
    }
}
struct Fixture {
    items: FakeItems,
    vcs: FakeVcs,
    files: FakeFiles,
    texts: FakeTexts,
}
impl Fixture {
    fn new(load: Result<ItemSpec, ItemError>) -> Self {
        let log = Arc::new(Mutex::new(vec![]));
        Self {
            items: FakeItems {
                log: log.clone(),
                answer: load,
            },
            vcs: FakeVcs {
                log: log.clone(),
                current: None,
                exists: None,
            },
            files: FakeFiles {
                log: log.clone(),
                answer: None,
            },
            texts: FakeTexts { log, answer: None },
        }
    }
    fn reading(current: Result<String, ToolError>, exists: bool, text: &str, areas: Areas) -> Self {
        let mut f = Self::new(Ok(spec(Areas::named(&["c"]))));
        f.vcs.current = Some(current);
        f.vcs.exists = Some(Ok(exists));
        f.files.answer = Some(Ok(text.into()));
        f.texts.answer = Some(Ok(spec(areas)));
        f
    }
    fn call(&self, base: &str) -> Areas {
        start_areas(
            &self.items,
            &self.vcs,
            &self.files,
            &self.texts,
            "901",
            base,
        )
    }
    fn check(&self, expected: &[String]) {
        assert_eq!(*self.items.log.lock().unwrap(), expected);
    }
}
fn through_exists() -> Vec<String> {
    vec!["load 901".into(), "current".into(), format!("exists {BR}")]
}
fn through_file(branch: &str) -> Vec<String> {
    let mut log = through_exists();
    log.push(format!("file {branch} {PATH}"));
    log
}
fn all(branch: &str, text: &str) -> Vec<String> {
    let mut log = through_file(branch);
    log.push(format!("text {PATH} {text}"));
    log
}

#[test] // 15
fn refusal_names_queue_path_and_missing_parts_or_passes_complete_card() {
    let s = ItemSpec::new("901", "w", Lane::Behavior, None)
        .with_path(PATH)
        .with_card(DiscoveryCard::new(true, false, true, 2));
    assert_eq!(
        card_refusal(&s, "p1", std::path::Path::new("/q/queue.toml"))
            .unwrap()
            .text(),
        concat!(
            me!(),
            " refused: item 901 has no complete discovery card\nWhy: projects.p1.card_gate = true in /q/queue.toml, so a fresh item starts only with a complete card; docs/items/item-901-w.md: no Problem bullet with text under ## Discovery card\nNext: write the missing parts in docs/items/item-901-w.md and commit them, or set projects.p1.card_gate = false in /q/queue.toml, then run again"
        )
    );
    assert!(
        card_refusal(
            &s.with_card(DiscoveryCard::new(true, true, true, 2)),
            "p1",
            std::path::Path::new("/q/queue.toml")
        )
        .is_none()
    );
    let s = ItemSpec::new("901", "w", Lane::Behavior, None).with_card(DiscoveryCard::unread());
    let r = card_refusal(&s, "p1", std::path::Path::new("/q/queue.toml")).unwrap();
    assert!(
        r.text()
            .lines()
            .nth(1)
            .unwrap()
            .ends_with("docs/items/item-901-*.md: the item file cannot be read")
    );
}
fn ready() -> Fixture {
    let mut f = Fixture::new(Ok(
        spec(Areas::named(&["a"])).with_card(DiscoveryCard::new(true, true, true, 2))
    ));
    f.vcs.current = Some(Ok("main".into()));
    f.vcs.exists = Some(Ok(false));
    f.files.answer = Some(Ok("TEXT".into()));
    f.texts.answer = Some(Ok(
        spec(Areas::named(&["b"])).with_card(DiscoveryCard::new(true, true, false, 3))
    ));
    f
}
fn call(f: &Fixture, base: Option<&str>) -> Option<ItemSpec> {
    start_spec(&f.items, &f.vcs, &f.files, &f.texts, "901", base)
}
#[test] // 16
fn start_spec_uses_sessions_file_only_when_fresh_and_fails_closed() {
    let f = ready();
    assert_eq!(call(&f, None), f.items.answer.clone().ok());
    f.check(&through_exists());
    let f = ready();
    assert_eq!(call(&f, Some("main")), f.texts.answer.clone().unwrap().ok());
    f.check(&all("main", "TEXT"));
    for text_failure in [false, true] {
        let mut f = ready();
        if text_failure {
            f.texts.answer = Some(Err(ItemError::NotFound { item: "901".into() }));
        } else {
            f.files.answer = Some(Err(failed("git cat-file", "fatal: missing")));
        }
        let s = call(&f, Some("main")).unwrap();
        assert_eq!(s.card().gaps(), [DiscoveryGap::Unread]);
        assert_eq!(s.path(), Some(PATH));
        f.check(&if text_failure {
            all("main", "TEXT")
        } else {
            through_file("main")
        });
    }
    for base in [None, Some("main")] {
        let mut f = ready();
        f.vcs.exists = Some(Ok(true));
        assert_eq!(call(&f, base), None);
        f.check(&through_exists());
        let mut f = ready();
        f.vcs.exists = Some(Err(failed("git show-ref", "exit 128")));
        assert_eq!(
            call(&f, base).unwrap().card().gaps(),
            [DiscoveryGap::Unread]
        );
        f.check(&through_exists());
        let mut f = ready();
        f.vcs.current = Some(Ok(BR.into()));
        f.vcs.exists = None;
        assert_eq!(call(&f, base), None);
        f.check(&["load 901".into(), "current".into()]);
        let f = Fixture::new(Err(ItemError::NotFound { item: "901".into() }));
        assert_eq!(call(&f, base), None);
        f.check(&["load 901".into()]);
        let f = Fixture::new(Ok(ItemSpec::new("901", "w", Lane::Behavior, None)));
        assert_eq!(call(&f, base), None);
        f.check(&["load 901".into()]);
    }
}
