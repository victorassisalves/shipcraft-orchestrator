//! Item 035, criteria 1–4: start commit selection and fail-closed port ordering.
use shipmaster_core::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type Log = Arc<Mutex<Vec<String>>>;
const PATH: &str = "docs/items/item-901-readme-word.md";
const BR: &str = "item/901-readme-word";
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
#[test] // AC 1
fn absent_item_branch_reads_base_even_when_head_is_detached() {
    for (base, current) in [
        ("main", Ok("other".into())),
        ("trunk", Ok("other".into())),
        (
            "main",
            Err(failed("git symbolic-ref", "HEAD is not on a branch")),
        ),
    ] {
        let f = Fixture::reading(current, false, "TEXT", Areas::named(&["b", "cli"]));
        assert_eq!(f.call(base), Areas::named(&["b", "cli"]));
        f.check(&all(base, "TEXT"));
    }
}
#[test] // AC 2
fn existing_item_branch_reads_its_tip_including_whole_project_text() {
    for areas in [Areas::named(&["d"]), Areas::whole()] {
        let f = Fixture::reading(Ok("main".into()), true, "TEXT2", areas.clone());
        assert_eq!(f.call("main"), areas);
        f.check(&all(BR, "TEXT2"));
    }
}
#[test] // AC 3
fn item_branch_checked_out_in_project_uses_loaded_areas_without_reading_a_commit() {
    let mut f = Fixture::new(Ok(spec(Areas::named(&["c"]))));
    f.vcs.current = Some(Ok(BR.into()));
    assert_eq!(f.call("main"), Areas::named(&["c"]));
    f.check(&["load 901".into(), "current".into()]);
}
#[test] // AC 4
fn every_failure_returns_whole_project_and_stops_at_the_failing_port() {
    for answer in [
        Err(ItemError::NotFound { item: "901".into() }),
        Ok(ItemSpec::new("901", "t", Lane::Mechanical, None)),
        Ok(spec_at("docs/items/notes.md", Areas::named(&["c"]))),
        Ok(spec_at(
            "/elsewhere/item-901-readme-word.md",
            Areas::named(&["c"]),
        )),
    ] {
        let f = Fixture::new(answer);
        assert_eq!(f.call("main"), Areas::whole());
        f.check(&["load 901".into()]);
    }
    let mut f = Fixture::new(Ok(spec(Areas::named(&["c"]))));
    f.vcs.current = Some(Ok("main".into()));
    f.vcs.exists = Some(Err(failed("git show-ref", "exit 128")));
    assert_eq!(f.call("main"), Areas::whole());
    f.check(&through_exists());

    let mut f = Fixture::new(Ok(spec(Areas::named(&["c"]))));
    f.vcs.current = Some(Ok("main".into()));
    f.vcs.exists = Some(Ok(false));
    f.files.answer = Some(Err(failed("git cat-file", "exit 128: fatal: x")));
    assert_eq!(f.call("main"), Areas::whole());
    f.check(&through_file("main"));

    let mut f = Fixture::reading(Ok("main".into()), false, "TEXT", Areas::whole());
    f.texts.answer = Some(Err(ItemError::Unreadable {
        path: PATH.into(),
        detail: "line 4: bad".into(),
    }));
    assert_eq!(f.call("main"), Areas::whole());
    f.check(&all("main", "TEXT"));
}
