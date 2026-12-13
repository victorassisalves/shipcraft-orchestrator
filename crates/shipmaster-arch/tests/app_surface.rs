//! Item 099: entry points reach the workspace through the app layer only.
use shipmaster_arch::{
    APP_CORE_NAMES, ENTRY_WORKSPACE_DEPENDENCIES, app_adapter_type_violations,
    app_extern_crate_violations, app_re_export_violations, entry_dependency_violations,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use toml::Table;

const LIB: &str = "crates/shipmaster-app/src/lib.rs";
const RULES: &str = "crates/shipmaster-app/src/rules.rs";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn layer_crates(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let path = root.join("architecture/blueprint.toml");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let blueprint: Table = text.parse().expect("blueprint TOML");
    blueprint["layers"]
        .as_table()
        .expect("blueprint layers")
        .iter()
        .map(|(name, layer)| {
            let crates = layer["crates"]
                .as_array()
                .expect("layer crates")
                .iter()
                .map(|name| name.as_str().expect("crate name").to_owned())
                .collect();
            (name.clone(), crates)
        })
        .collect()
}

fn sources(root: &Path, crates: &BTreeSet<String>) -> Vec<(String, String)> {
    fn visit(root: &Path, directory: &Path, found: &mut Vec<(String, String)>) {
        for entry in
            fs::read_dir(directory).unwrap_or_else(|e| panic!("{}: {e}", directory.display()))
        {
            let path = entry.expect("source directory entry").path();
            if path.is_dir() {
                visit(root, &path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let relative = path
                    .strip_prefix(root)
                    .expect("source under repository root")
                    .to_str()
                    .expect("UTF-8 source path")
                    .replace('\\', "/");
                let text =
                    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                found.push((relative, text));
            }
        }
    }

    let mut found = Vec::new();
    for name in crates {
        let directory = root.join("crates").join(name).join("src");
        assert!(directory.is_dir(), "crate `{name}` has no src/ directory");
        visit(root, &directory, &mut found);
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn dependencies_from_metadata(json: &str) -> BTreeMap<String, BTreeSet<String>> {
    let metadata: serde_json::Value = serde_json::from_str(json).expect("cargo metadata JSON");
    let packages = metadata["packages"].as_array().expect("packages");
    packages
        .iter()
        .map(|package| {
            let name = package["name"].as_str().expect("package name").to_owned();
            let dependencies = package["dependencies"]
                .as_array()
                .expect("dependencies")
                .iter()
                .filter(|dependency| dependency["kind"].as_str() != Some("dev"))
                .map(|dependency| dependency["name"].as_str().expect("name").to_owned())
                .collect();
            (name, dependencies)
        })
        .collect()
}

fn workspace_crates(root: &Path) -> BTreeMap<String, BTreeSet<String>> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(root)
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    dependencies_from_metadata(&String::from_utf8(output.stdout).expect("UTF-8"))
}

fn extern_crate(path: &str, name: &str) -> String {
    format!(
        "`{path}` has `pub extern crate {name}`, which hands an entry point a whole crate through shipmaster-app (ADR-012, item 099). Fix: drop `pub`."
    )
}
fn re_export(path: &str, what: &str) -> String {
    format!(
        "`{path}` has a `pub use` of {what}; shipmaster-app re-exports only the core names of `APP_CORE_NAMES`, each by its own name (ADR-012, item 099). Fix: keep the item private to shipmaster-app."
    )
}
fn type_alias(path: &str, alias: &str, first: &str) -> String {
    format!(
        "`{path}` has `pub type {alias}`, which aliases `{first}`, a core or adapter item shipmaster-app does not re-export (ADR-012, item 099). Fix: keep the alias private to shipmaster-app (`pub(crate)`)."
    )
}
fn adapter_type(path: &str, item: &str, label: &str) -> String {
    format!(
        "`{path}` names the adapter item `{item}` in {label}, which an entry point reaches through shipmaster-app (ADR-012, item 099). Fix: make it `pub(crate)`, or wrap the type in an shipmaster-app type whose field is private."
    )
}
fn dependency(name: &str, on: &str) -> String {
    format!(
        "`{name}` (layer `entry`) depends on the workspace crate `{on}`; an entry crate depends on `shipmaster-app` and `shipmaster-platform` only (ADR-012, item 099). Fix: reach it through shipmaster-app's use cases, or make it a dev-dependency if only tests use it."
    )
}
fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_pub_extern_crate_is_refused() {
    assert_eq!(
        app_extern_crate_violations(&[(
            LIB,
            "pub extern crate shipmaster_core;\npub extern crate shipmaster_adapter_git as git;\npub   extern\n  crate serde_json;"
        )]),
        vec![
            extern_crate(LIB, "shipmaster_core"),
            extern_crate(LIB, "shipmaster_adapter_git as git"),
            extern_crate(LIB, "serde_json")
        ]
    );
}
#[test]
fn a_private_extern_crate_passes() {
    assert_eq!(
        app_extern_crate_violations(&[(
            LIB,
            "extern crate shipmaster_core;\npub(crate) extern crate shipmaster_adapter_git;\n// pub extern crate shipmaster_core;"
        )]),
        Vec::<String>::new()
    );
}
#[test]
fn a_pub_use_of_an_adapter_item_is_refused() {
    assert_eq!(
        app_re_export_violations(&[
            (
                LIB,
                "pub use shipmaster_adapter_git::GitCli;\npub use ::shipmaster_adapter_notify::{CommandNotifier, NOTIFY_TIMEOUT};"
            ),
            (
                RULES,
                "pub use shipmaster_adapter_journal::clock::SystemClock as Clock;"
            )
        ]),
        vec![
            re_export(LIB, "`shipmaster_adapter_git::GitCli`, an adapter item"),
            re_export(
                LIB,
                "`shipmaster_adapter_notify::CommandNotifier`, an adapter item"
            ),
            re_export(
                LIB,
                "`shipmaster_adapter_notify::NOTIFY_TIMEOUT`, an adapter item"
            ),
            re_export(
                RULES,
                "`shipmaster_adapter_journal::clock::SystemClock`, an adapter item"
            )
        ]
    );
}
#[test]
fn a_whole_crate_or_a_glob_re_export_is_refused() {
    assert_eq!(
        app_re_export_violations(&[(
            LIB,
            "pub use shipmaster_core;\npub use shipmaster_adapter_git;\npub use shipmaster_core::*;\npub use shipmaster_core::status::*;\npub use shipmaster_adapter_agent::{self};\npub use shipmaster_core as core;"
        )]),
        vec![
            re_export(LIB, "the whole crate `shipmaster_core`"),
            re_export(LIB, "the whole crate `shipmaster_adapter_git`"),
            re_export(LIB, "`shipmaster_core::*`, a glob"),
            re_export(LIB, "`shipmaster_core::status::*`, a glob"),
            re_export(LIB, "the whole crate `shipmaster_adapter_agent`"),
            re_export(LIB, "the whole crate `shipmaster_core`")
        ]
    );
}
#[test]
fn a_renamed_core_re_export_is_refused() {
    assert_eq!(
        app_re_export_violations(&[(
            LIB,
            "pub use shipmaster_core::Refusal as AppRefusal;\npub use shipmaster_core::{RunEvent, QueueStop as Stop};"
        )]),
        vec![
            re_export(LIB, "`shipmaster_core::Refusal` as `AppRefusal`"),
            re_export(LIB, "`shipmaster_core::QueueStop` as `Stop`")
        ]
    );
}
#[test]
fn a_core_name_beyond_the_seven_is_refused() {
    assert_eq!(
        APP_CORE_NAMES,
        [
            "PendingChoice",
            "QueueStop",
            "Refusal",
            "RefusalCode",
            "RunEvent",
            "merge_wait_minutes",
            "refusal_arg"
        ]
    );
    assert_eq!(
        app_re_export_violations(&[(
            LIB,
            r#"
pub use shipmaster_core::{
    PendingChoice, QueueStop, Refusal, RefusalCode, RunEvent,
    merge_wait_minutes, refusal_arg, // the seven
    QueueSpec,
    status::StatusView,
};
"#
        )]),
        vec![
            re_export(LIB, "`shipmaster_core::QueueSpec`"),
            re_export(LIB, "`shipmaster_core::status::StatusView`")
        ]
    );
}
#[test]
fn a_pub_type_alias_of_a_core_or_adapter_item_is_refused() {
    assert_eq!(
        app_re_export_violations(&[(
            LIB,
            r#"
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{QueueSpec, Refusal};
pub type Git = GitCli;
pub type Spec = QueueSpec;
pub type Ports = shipmaster_core::RunPorts<'static>;
pub type Shipcraft = ::shipmaster_adapter_shipcraft::ShipcraftCli;
"#
        )]),
        vec![
            type_alias(LIB, "Git", "GitCli"),
            type_alias(LIB, "Spec", "QueueSpec"),
            type_alias(LIB, "Ports", "shipmaster_core::RunPorts"),
            type_alias(
                LIB,
                "Shipcraft",
                "shipmaster_adapter_shipcraft::ShipcraftCli"
            )
        ]
    );
}
#[test]
fn the_seven_core_names_and_app_items_may_be_re_exported() {
    assert_eq!(
        app_re_export_violations(&[(
            LIB,
            r#"
pub use shipmaster_core::{PendingChoice, QueueStop, Refusal, RefusalCode, RunEvent, merge_wait_minutes, refusal_arg};
pub use crate::rules::{Environment, RunRequest as Request};
pub(crate) use shipmaster_adapter_git::GitCli;
use shipmaster_core::*;
pub use serde_json::Value;
use shipmaster_core::Refusal;
pub type Checked = Result<RunChecked, Refusal>;
pub(crate) type Git = GitCli;
// pub use shipmaster_core::QueueSpec;
"#
        )]),
        Vec::<String>::new()
    );
}
#[test]
fn an_imported_adapter_type_in_a_pub_fn_is_refused() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_notify::CommandNotifier;
pub fn notify_program(command: &str, path: &str) -> Result<CommandNotifier, Refusal> {
    CommandNotifier::new(path)
}
impl Holder {
    pub fn notifier(
        &self,
        program: &CommandNotifier,
    ) -> Option<&CommandNotifier> { None }
}
"#
        )]),
        vec![
            adapter_type(
                RULES,
                "CommandNotifier",
                "the public function `notify_program`"
            ),
            adapter_type(RULES, "CommandNotifier", "the public function `notifier`")
        ]
    );
}
#[test]
fn an_adapter_path_or_renamed_import_in_a_pub_fn_is_refused() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_git::GitCli as Git;
pub fn git() -> Git { make() }
pub fn shipcraft(cli: &shipmaster_adapter_shipcraft::ShipcraftCli, git: &::shipmaster_adapter_git::GitCli) {}
pub const fn draft(_: Option<Git>) {}
"#
        )]),
        vec![
            adapter_type(RULES, "Git", "the public function `git`"),
            adapter_type(
                RULES,
                "shipmaster_adapter_shipcraft::ShipcraftCli",
                "the public function `shipcraft`"
            ),
            adapter_type(
                RULES,
                "shipmaster_adapter_git::GitCli",
                "the public function `shipcraft`"
            ),
            adapter_type(RULES, "Git", "the public function `draft`")
        ]
    );
}
#[test]
fn an_adapter_type_in_a_pub_field_is_refused() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_notify::CommandNotifier;
use shipmaster_adapter_item_files::ItemLockFiles;
pub struct RunChecked {
    pub queue: Option<QueueSpec>,
    pub notifier: Option<CommandNotifier>,
    pub locks: std::collections::BTreeMap<String, ItemLockFiles>,
}
pub struct Wrapped(pub ItemLockFiles, pub(crate) CommandNotifier);
pub struct Refs<'a>(pub &'a CommandNotifier, pub (ItemLockFiles, u8), pub [ItemLockFiles; 2], pub ::shipmaster_adapter_git::GitCli);
"#
        )]),
        vec![
            adapter_type(RULES, "CommandNotifier", "the public field `notifier`"),
            adapter_type(RULES, "ItemLockFiles", "the public field `locks`"),
            adapter_type(RULES, "ItemLockFiles", "a public tuple field"),
            adapter_type(RULES, "CommandNotifier", "a public tuple field"),
            adapter_type(RULES, "ItemLockFiles", "a public tuple field"),
            adapter_type(RULES, "ItemLockFiles", "a public tuple field"),
            adapter_type(
                RULES,
                "shipmaster_adapter_git::GitCli",
                "a public tuple field"
            )
        ]
    );
}
#[test]
fn an_adapter_type_in_a_pub_enum_const_static_trait_or_struct_is_refused() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_agent::{AgentCli, SESSION_MARKER};
pub enum Runner { Agent(AgentCli), Nothing }
pub const MARKER: &str = SESSION_MARKER;
pub static DEFAULT_MARKER: &str = shipmaster_adapter_agent::SESSION_MARKER;
pub trait Wiring { fn agents(&self) -> AgentCli; }
pub struct Generic<T = AgentCli> { inner: T }
"#
        )]),
        vec![
            adapter_type(RULES, "AgentCli", "the public enum `Runner`"),
            adapter_type(RULES, "SESSION_MARKER", "the public constant `MARKER`"),
            adapter_type(
                RULES,
                "shipmaster_adapter_agent::SESSION_MARKER",
                "the public static `DEFAULT_MARKER`"
            ),
            adapter_type(RULES, "AgentCli", "the public trait `Wiring`"),
            adapter_type(RULES, "AgentCli", "the public struct `Generic`")
        ]
    );
}
#[test]
fn private_items_and_bodies_may_name_adapter_types() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_item_files::QueueFile;
use shipmaster_adapter_notify::CommandNotifier;
pub struct PreparedQueue { source: QueueFile, pub(crate) notifier: Option<CommandNotifier> }
pub fn prepare() { QueueFile::new(); }
pub(crate) fn wire() -> CommandNotifier { make() }
fn private(_: QueueFile) {}
pub struct NotifyProgram(pub(crate) CommandNotifier);
pub struct Kept(pub(super) CommandNotifier, pub(in crate::rules) QueueFile);
pub(self) fn kept() -> QueueFile { make() }
pub fn named(_: MyQueueFile, _: QueueFileView) {}
// pub fn old() -> CommandNotifier {}
"#
        )]),
        Vec::<String>::new()
    );
}
#[test]
fn an_entry_crate_depends_on_orq_app_and_orq_platform_only() {
    assert_eq!(
        ENTRY_WORKSPACE_DEPENDENCIES,
        ["shipmaster-app", "shipmaster-platform"]
    );
    let mut crates: BTreeMap<_, _> = [
        "shipmaster-app",
        "shipmaster-platform",
        "shipmaster-core",
        "shipmaster-adapter-git",
        "shipmaster-app2",
        "shipmaster-adapter-notify",
    ]
    .into_iter()
    .map(|name| (name.to_owned(), BTreeSet::new()))
    .collect();
    crates.insert(
        "shipmaster-cli".to_owned(),
        set(&[
            "shipmaster-app",
            "shipmaster-platform",
            "shipmaster-core",
            "shipmaster-adapter-git",
            "shipmaster-app2",
            "serde_json",
        ]),
    );
    crates.insert("orq-board".to_owned(), set(&["shipmaster-adapter-notify"]));
    assert_eq!(
        entry_dependency_violations(&set(&["shipmaster-cli", "orq-board"]), &crates),
        vec![
            dependency("orq-board", "shipmaster-adapter-notify"),
            dependency("shipmaster-cli", "shipmaster-adapter-git"),
            dependency("shipmaster-cli", "shipmaster-app2"),
            dependency("shipmaster-cli", "shipmaster-core")
        ]
    );
}
#[test]
fn an_entry_crate_may_use_crates_io_crates() {
    let crates = BTreeMap::from([
        (
            "shipmaster-cli".to_owned(),
            set(&[
                "shipmaster-app",
                "shipmaster-platform",
                "serde_json",
                "signal-hook",
            ]),
        ),
        ("shipmaster-app".to_owned(), set(&[])),
        ("shipmaster-platform".to_owned(), set(&[])),
    ]);
    assert_eq!(
        entry_dependency_violations(&set(&["shipmaster-cli", "orq-mcp"]), &crates),
        Vec::<String>::new()
    );
}
#[test]
fn the_workspace_entry_crates_depend_on_orq_app_and_orq_platform_only() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let entry = layers.get("entry").expect("entry layer");
    assert!(entry.contains("shipmaster-cli"));
    assert_eq!(
        entry_dependency_violations(entry, &workspace_crates(&root)),
        Vec::<String>::new()
    );
}
#[test]
fn the_app_layer_sources_hand_out_no_adapter_and_no_other_core_name() {
    let root = repo_root();
    let layers = layer_crates(&root);
    let sources = sources(&root, layers.get("app").expect("app layer"));
    assert!(sources.iter().any(|(path, _)| path == RULES));
    let borrowed: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let mut found = app_extern_crate_violations(&borrowed);
    found.extend(app_re_export_violations(&borrowed));
    found.extend(app_adapter_type_violations(&borrowed));
    assert_eq!(
        found,
        Vec::<String>::new(),
        "app surface violations:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_tuple_struct_where_clause_is_part_of_its_header() {
    assert_eq!(
        app_adapter_type_violations(&[(
            RULES,
            r#"
use shipmaster_adapter_git::GitCli;
pub struct Wrapper<T>(T, GitCli) where T: Into<GitCli>;
pub struct Spread<T>(pub T)
where
    T: AsRef<shipmaster_adapter_git::GitCli>;
pub(crate) struct Hidden<T>(T) where T: Into<GitCli>;
"#
        )]),
        vec![
            adapter_type(RULES, "GitCli", "the public struct `Wrapper`"),
            adapter_type(
                RULES,
                "shipmaster_adapter_git::GitCli",
                "the public struct `Spread`"
            )
        ]
    );
}

#[test]
fn a_root_use_group_is_read() {
    let source = "use {shipmaster_adapter_notify::CommandNotifier, std::path::Path};\npub fn take(_: CommandNotifier, _: &Path) {}\npub type Program = CommandNotifier;\npub use {shipmaster_adapter_git::GitCli};";
    assert_eq!(
        app_adapter_type_violations(&[(RULES, source)]),
        vec![adapter_type(
            RULES,
            "CommandNotifier",
            "the public function `take`"
        )]
    );
    assert_eq!(
        app_re_export_violations(&[(RULES, source)]),
        vec![
            type_alias(RULES, "Program", "CommandNotifier"),
            re_export(RULES, "`shipmaster_adapter_git::GitCli`, an adapter item")
        ]
    );
}

#[test]
fn a_crate_alias_is_resolved() {
    let source = "use shipmaster_adapter_notify as notify;\npub use notify::CommandNotifier;\npub fn f(_: notify::CommandNotifier) {}\nfn private(_: notify::CommandNotifier) {}";
    assert_eq!(
        app_re_export_violations(&[(RULES, source)]),
        vec![re_export(
            RULES,
            "`shipmaster_adapter_notify::CommandNotifier`, an adapter item"
        )]
    );
    assert_eq!(
        app_adapter_type_violations(&[(RULES, source)]),
        vec![adapter_type(
            RULES,
            "notify::CommandNotifier",
            "the public function `f`"
        )]
    );
}

#[test]
fn a_raw_identifier_alias_is_matched() {
    let source = "use shipmaster_adapter_git::GitCli as r#Git;\npub fn f(_: r#Git) {}";
    assert_eq!(
        app_adapter_type_violations(&[(RULES, source)]),
        vec![adapter_type(RULES, "r#Git", "the public function `f`")]
    );
}

#[test]
fn a_core_crate_alias_names_no_adapter_item() {
    let source = "use shipmaster_core as core;\npub fn inspect(_: core::QueueSpec) {}\npub use core::QueueSpec;";
    assert_eq!(
        app_adapter_type_violations(&[(RULES, source)]),
        Vec::<String>::new()
    );
    assert_eq!(
        app_re_export_violations(&[(RULES, source)]),
        vec![re_export(RULES, "`shipmaster_core::QueueSpec`")]
    );
}

#[test]
fn a_chained_crate_alias_is_resolved() {
    let source = "use git as git2;\nuse shipmaster_adapter_git as git;\npub use git2::GitCli;\npub fn f(_: git2::GitCli) {}";
    assert_eq!(
        app_re_export_violations(&[(RULES, source)]),
        vec![re_export(
            RULES,
            "`shipmaster_adapter_git::GitCli`, an adapter item"
        )]
    );
    assert_eq!(
        app_adapter_type_violations(&[(RULES, source)]),
        vec![adapter_type(
            RULES,
            "git2::GitCli",
            "the public function `f`"
        )]
    );
}
