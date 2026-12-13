//! The architecture judges (ADR-004, BDR-001 ER-1, item 074). The tests in
//! `tests/` read `architecture/blueprint.toml`, every crate manifest and the
//! crates' sources, and fail when a judge here returns a message: a crate that
//! depends on something its layer does not allow, a core source that reaches
//! the outside, or a test in a product crate's `src/`, or a crate root without
//! item 075's panic block (item 084).
#![forbid(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    reason = "product code returns an error and never panics; tests may (item 075)"
)]

use std::collections::{BTreeMap, BTreeSet};

/// One layer of `architecture/blueprint.toml`.
pub struct Layer {
    pub crates: BTreeSet<String>,
    pub may_depend_on: BTreeSet<String>,
    /// `None`: no limit on crates.io dependencies.
    pub external: Option<BTreeSet<String>>,
}

pub fn violations(
    layers: &BTreeMap<String, Layer>,
    crates: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<String> {
    let mut found = Vec::new();
    let layer_of = |name: &str| {
        layers
            .iter()
            .filter(|(_, layer)| layer.crates.contains(name))
            .map(|(layer_name, _)| layer_name.as_str())
            .collect::<Vec<_>>()
    };

    for (layer_name, layer) in layers {
        for listed in &layer.crates {
            if !crates.contains_key(listed) {
                found.push(format!(
                    "blueprint layer `{layer_name}` lists `{listed}`, which is not in crates/. \
                     Fix: remove it from architecture/blueprint.toml or create the crate."
                ));
            }
        }
        for allowed in &layer.may_depend_on {
            if !layers.contains_key(allowed) {
                found.push(format!(
                    "blueprint layer `{layer_name}` may depend on `{allowed}`, which is not a layer. \
                     Fix: correct the name in architecture/blueprint.toml."
                ));
            }
        }
    }

    for (name, dependencies) in crates {
        let owners = layer_of(name);
        let [owner] = owners.as_slice() else {
            found.push(format!(
                "crate `{name}` is in {} layers; it must be in exactly one. \
                 Fix: list it under one layer's `crates` in architecture/blueprint.toml.",
                owners.len()
            ));
            continue;
        };
        let layer = &layers[*owner];
        for dependency in dependencies {
            if crates.contains_key(dependency) {
                let target = layer_of(dependency);
                if target.as_slice() == [*owner] && !layer.may_depend_on.contains(*owner) {
                    found.push(format!(
                        "`{name}` (layer `{owner}`) depends on `{dependency}`, a crate of its own \
                         layer, which `{owner}` may not use. Fix: move the shared code into a \
                         layer both may use, or list `{owner}` in its own `may_depend_on` in \
                         architecture/blueprint.toml with an ADR."
                    ));
                    continue;
                }
                let allowed = target.iter().all(|t| layer.may_depend_on.contains(*t));
                if !allowed {
                    found.push(format!(
                        "`{name}` (layer `{owner}`) depends on `{dependency}` (layer `{}`), \
                         which `{owner}` may not use. Fix: move the code behind a port in the \
                         core, or change the blueprint with an ADR.",
                        target.join(", ")
                    ));
                }
            } else if let Some(external) = &layer.external
                && !external.contains(dependency)
            {
                found.push(format!(
                    "`{name}` (layer `{owner}`) depends on the external crate `{dependency}`, \
                     which is not in the layer's `external` list. Fix: keep it in an adapter, \
                     or add it to the list in architecture/blueprint.toml with the reason in the PR."
                ));
            }
        }
    }
    found
}

/// The standard library modules the core may not use (item 074, ADR-012).
const CORE_MODULES: [&str; 7] = ["env", "fs", "io", "net", "os", "process", "thread"];

/// The clocks of `std::time` the core may not use.
const CORE_CLOCKS: [&str; 2] = ["Instant", "SystemTime"];

/// The print macros the core may not use.
const CORE_MACROS: [&str; 5] = ["dbg!", "eprint!", "eprintln!", "print!", "println!"];

/// Item 074: `(path, text)` of each source file of a core crate; one message per file and per
/// outside-reaching name it uses.
pub fn core_purity_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let grouped = group_paths(&code);
        let names = CORE_MODULES
            .iter()
            .map(|m| format!("std::{m}"))
            .chain(CORE_CLOCKS.iter().map(|k| format!("std::time::{k}")));
        let mut used: Vec<String> = names
            .filter(|name| {
                contains_bounded(&code, name, true)
                    || grouped
                        .iter()
                        .any(|p| p == name || p.starts_with(&format!("{name}::")))
            })
            .collect();
        used.extend(
            CORE_MACROS
                .iter()
                .filter(|name| contains_bounded(&code, name, false))
                .map(|name| (*name).to_owned()),
        );
        for what in used {
            found.push(format!(
                "`{path}` uses `{what}`, which the core may not use: it reaches the outside only \
                 through ports (ADR-004, ADR-012). Fix: put the work behind a port in the core and \
                 implement the port in an adapter."
            ));
        }
    }
    found
}

/// Item 074: `(path, text)` of each source file of a product crate; one message per file and per
/// test marker it holds.
pub fn unit_test_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let markers = [("cfg(test)", "#[cfg(test)]"), ("#[test]", "#[test]")];
        for (needle, what) in markers {
            if code.contains(needle) {
                found.push(format!(
                    "`{path}` has `{what}`, a test in src/, where the Shipcraft lock does not see \
                     it (.shipcraft.toml `test_globs`). Fix: move the test to the crate's tests/ \
                     folder."
                ));
            }
        }
    }
    found
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_path_char(c: char) -> bool {
    is_word(c) || c == ':'
}

/// The code text: each line cut at its first `//`, and each run of whitespace dropped unless
/// word characters stand on both sides of it, where it becomes one space.
fn code_text(text: &str) -> String {
    let joined = text
        .lines()
        .map(|line| line.find("//").map_or(line, |cut| &line[..cut]))
        .collect::<Vec<_>>()
        .join("\n");
    let mut code = String::with_capacity(joined.len());
    let mut pending_space = false;
    for c in joined.chars() {
        if c.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && code.chars().next_back().is_some_and(is_word) && is_word(c) {
            code.push(' ');
        }
        pending_space = false;
        code.push(c);
    }
    code
}

/// Whether `needle` appears in `code` with no word character right before it and, when
/// `bounded_after`, none right after it.
fn contains_bounded(code: &str, needle: &str, bounded_after: bool) -> bool {
    code.match_indices(needle).any(|(at, _)| {
        let before_ok = !code[..at].chars().next_back().is_some_and(is_word);
        let after_ok = !bounded_after
            || !code[at + needle.len()..]
                .chars()
                .next()
                .is_some_and(is_word);
        before_ok && after_ok
    })
}

/// Every path the `std` groups (`std::…::{…}`) of `code` give, at any depth.
fn group_paths(code: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for (at, _) in code.match_indices("::{") {
        let start = code[..at]
            .char_indices()
            .rev()
            .take_while(|(_, c)| is_path_char(*c))
            .last()
            .map_or(at, |(i, _)| i);
        // A leading `::` counts as nothing (`::std` is `std`); the code text joins it to the
        // `use` keyword before it (`use ::std::{` reads `use::std::{`), so that keyword goes too.
        let path = &code[start..at];
        let prefix = path
            .strip_prefix("use::")
            .unwrap_or(path)
            .trim_start_matches(':');
        if prefix == "std" || prefix.starts_with("std::") {
            group_items(prefix, &code[at + 3..], &mut paths);
        }
    }
    paths
}

/// Reads the items of a group whose text starts right after its `{`, pushing the paths they
/// give; returns how many bytes it read, its closing `}` included.
fn group_items(prefix: &str, rest: &str, paths: &mut Vec<String>) -> usize {
    let mut at = 0;
    loop {
        let item = &rest[at..];
        let path_len = item
            .char_indices()
            .find(|(_, c)| !is_path_char(*c))
            .map_or(item.len(), |(i, _)| i);
        let item_path = &item[..path_len];
        at += path_len;
        if let Some(inner) = item_path.strip_suffix("::")
            && rest[at..].starts_with('{')
        {
            let inner_prefix = format!("{prefix}::{inner}");
            at += 1 + group_items(&inner_prefix, &rest[at + 1..], paths);
        } else if !item_path.is_empty() {
            paths.push(format!("{prefix}::{item_path}"));
        }
        // Skip the rest of the item (an `as` alias) up to its top-level `,` or the group's `}`.
        let mut depth = 0usize;
        let mut chars = rest[at..].char_indices();
        loop {
            let Some((i, c)) = chars.next() else {
                return rest.len();
            };
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => return at + i + 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    at += i + 1;
                    break;
                }
                _ => {}
            }
        }
    }
}

/// Item 084: `(path, text)` of each crate root (the `src_path` of each lib or bin target); one
/// message per root whose leading inner attributes do not include item 075's panic block.
pub fn panic_block_violations(roots: &[(&str, &str)]) -> Vec<String> {
    let wanted: Vec<String> = ["forbid", "deny"]
        .iter()
        .map(|level| code_text(&panic_block(level)))
        .collect();
    let mut found = Vec::new();
    for (path, text) in roots {
        let holds = leading_inner_attributes(text)
            .iter()
            .any(|attribute| wanted.contains(&code_text(attribute)));
        if !holds {
            found.push(format!(
                "`{path}` is a crate root without item 075's panic block: its leading inner \
                 attributes do not include it. Fix: copy the `#![forbid(clippy::unwrap_used, …)]` \
                 block of crates/shipmaster-core/src/lib.rs, unchanged, after the module comment and \
                 before the first item (`deny` in place of `forbid` only for an exception, item \
                 075 choice 5)."
            ));
        }
    }
    found
}

/// The six lints of item 075's panic block, in its order.
const PANIC_LINTS: [&str; 6] = [
    "unwrap_used",
    "expect_used",
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
];

/// The reason of item 075's panic block.
const PANIC_REASON: &str = "product code returns an error and never panics; tests may (item 075)";

/// Item 075's panic block at `level` (`forbid`, or `deny` for an exception), built from its
/// parts so that this file holds it only as its own attribute.
fn panic_block(level: &str) -> String {
    let lints: String = PANIC_LINTS
        .iter()
        .map(|lint| format!("clippy::{lint}, "))
        .collect();
    format!("#![{level}({lints}reason = \"{PANIC_REASON}\")]")
}

/// The inner attributes at the start of `text`, before its first item: whitespace and `//`
/// lines are skipped; an attribute that never closes ends the list.
fn leading_inner_attributes(text: &str) -> Vec<&str> {
    let mut attributes = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start();
        if rest.starts_with("//") {
            rest = rest.find('\n').map_or("", |end| &rest[end + 1..]);
        } else if rest.starts_with("#![") {
            let Some(len) = attribute_len(rest) else {
                break;
            };
            attributes.push(&rest[..len]);
            rest = &rest[len..];
        } else {
            break;
        }
    }
    attributes
}

/// The length of the attribute that starts `text` (`#![`), through its matching `]`, with
/// brackets counted and `"..."` strings skipped; `None` when it never closes.
fn attribute_len(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '[' => depth += 1,
            ']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            '"' => loop {
                match chars.next()?.1 {
                    '\\' => {
                        chars.next()?;
                    }
                    '"' => break,
                    _ => {}
                }
            },
            _ => {}
        }
    }
    None
}

/// Item 091: `(path, text)` of each source file outside the support layer; one message per file
/// and per OS-specific name it uses (`std::os`, `libc`, `"/bin/`, `"/tmp`).
pub fn os_specific_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let std_os = contains_bounded(&code, "std::os", true)
            || group_paths(&code)
                .iter()
                .any(|p| p == "std::os" || p.starts_with("std::os::"));
        let uses = [
            ("std::os", std_os),
            ("libc", contains_bounded(&code, "libc", true)),
            ("\"/bin/", code.contains("\"/bin/")),
            (
                "\"/tmp",
                code.contains("\"/tmp\"") || code.contains("\"/tmp/"),
            ),
        ];
        for (what, used) in uses {
            if used {
                found.push(format!(
                    "`{path}` uses `{what}`, which only the support layer may use (ADR-011). \
                     Fix: call shipmaster-platform, or add the operation there behind cfg(unix) and \
                     cfg(not(unix))."
                ));
            }
        }
    }
    found
}

/// Item 081: `(path, text)` of each source file; one message per file and per call that ends
/// the process (`process::exit`, `process::abort`, `libc::exit`, `libc::_exit`). The calls
/// are read in the code text, bounded on both sides, or as a path a `std::{…}` group gives.
pub fn exit_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let groups = group_paths(&code);
        let in_process = |name: &str| {
            contains_bounded(&code, &format!("process::{name}"), true)
                || groups.iter().any(|p| *p == format!("std::process::{name}"))
        };
        let calls = [
            ("process::exit", in_process("exit")),
            ("process::abort", in_process("abort")),
            ("libc::exit", contains_bounded(&code, "libc::exit", true)),
            ("libc::_exit", contains_bounded(&code, "libc::_exit", true)),
        ];
        for (name, called) in calls {
            if called {
                found.push(format!(
                    "`{path}` calls `{name}`; only `main` ends the process, by returning its \
                     exit code (ADR-012, item 081). Fix: return the result to the entry point \
                     and let its `main` return the code."
                ));
            }
        }
    }
    found
}

/// Item 099: the core names `shipmaster-app` may re-export, each by its own name (item 097).
pub const APP_CORE_NAMES: [&str; 7] = [
    "PendingChoice",
    "QueueStop",
    "Refusal",
    "RefusalCode",
    "RunEvent",
    "merge_wait_minutes",
    "refusal_arg",
];

/// Item 099: the workspace crates an entry crate may depend on (ADR-012).
pub const ENTRY_WORKSPACE_DEPENDENCIES: [&str; 2] = ["shipmaster-app", "shipmaster-platform"];

/// Item 099: `(path, text)` of each source file of the app layer; one message per
/// `pub extern crate`.
pub fn app_extern_crate_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        for start in bare_pub_starts(&code) {
            let Some(rest) = code[start..].strip_prefix("extern crate ") else {
                continue;
            };
            let name = rest.find(';').map_or(rest, |end| &rest[..end]);
            found.push(format!(
                "`{path}` has `pub extern crate {name}`, which hands an entry point a whole crate \
                 through shipmaster-app (ADR-012, item 099). Fix: drop `pub`."
            ));
        }
    }
    found
}

/// Item 099: `(path, text)` of each source file of the app layer; one message per binding a
/// `pub use` re-exports from the core or an adapter crate beyond `APP_CORE_NAMES` by their own
/// names, and per `pub type` that aliases a core or adapter item.
pub fn app_re_export_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let (uses, crates) = file_uses(&code);
        let aliases: BTreeSet<String> = crates.into_keys().collect();
        let forbidden: BTreeSet<String> = uses
            .iter()
            .flat_map(|(_, _, bindings)| bindings)
            .filter(|binding| {
                binding.adapter() || (binding.core() && !APP_CORE_NAMES.contains(&binding.last()))
            })
            .filter_map(|binding| {
                binding
                    .local
                    .as_deref()
                    .map(|local| unraw(local).to_owned())
            })
            .collect();
        let mut in_file: Vec<(usize, String)> = Vec::new();
        for (at, public, bindings) in &uses {
            if !public {
                continue;
            }
            for binding in bindings {
                if let Some(what) = binding.re_export() {
                    in_file.push((
                        *at,
                        format!(
                            "`{path}` has a `pub use` of {what}; shipmaster-app re-exports only the \
                             core names of `APP_CORE_NAMES`, each by its own name (ADR-012, item \
                             099). Fix: keep the item private to shipmaster-app."
                        ),
                    ));
                }
            }
        }
        for start in bare_pub_starts(&code) {
            let Some(rest) = code[start..].strip_prefix("type ") else {
                continue;
            };
            let alias = leading_word(rest);
            let from = start + "type ".len() + alias.len();
            let end = extent_end(&code, from, b";", false);
            let first = named_items(
                &code[from..end],
                &forbidden,
                &aliases,
                &["shipmaster_adapter_", "shipmaster_core::"],
            );
            if let Some(first) = first.first() {
                in_file.push((
                    start,
                    format!(
                        "`{path}` has `pub type {alias}`, which aliases `{first}`, a core or \
                         adapter item shipmaster-app does not re-export (ADR-012, item 099). Fix: keep \
                         the alias private to shipmaster-app (`pub(crate)`)."
                    ),
                ));
            }
        }
        in_file.sort_by_key(|(at, _)| *at);
        found.extend(in_file.into_iter().map(|(_, message)| message));
    }
    found
}

/// Item 099: `(path, text)` of each source file of the app layer; one message per public
/// function, field, struct, enum, constant, static or trait and per adapter item it names.
pub fn app_adapter_type_violations(sources: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        let code = code_text(text);
        let (uses, crates) = file_uses(&code);
        let aliases: BTreeSet<String> = crates
            .into_iter()
            .filter(|(_, real)| real.starts_with("shipmaster_adapter_"))
            .map(|(alias, _)| alias)
            .collect();
        let locals: BTreeSet<String> = uses
            .iter()
            .flat_map(|(_, _, bindings)| bindings)
            .filter(|binding| binding.adapter())
            .filter_map(|binding| {
                binding
                    .local
                    .as_deref()
                    .map(|local| unraw(local).to_owned())
            })
            .collect();
        for start in bare_pub_starts(&code) {
            let Some((label, extents)) = public_item(&code, start) else {
                continue;
            };
            let items = extents.into_iter().flat_map(|(from, end)| {
                named_items(
                    &code[from..end],
                    &locals,
                    &aliases,
                    &["shipmaster_adapter_"],
                )
            });
            for item in items {
                found.push(format!(
                    "`{path}` names the adapter item `{item}` in {label}, which an entry point \
                     reaches through shipmaster-app (ADR-012, item 099). Fix: make it `pub(crate)`, or \
                     wrap the type in an shipmaster-app type whose field is private."
                ));
            }
        }
    }
    found
}

/// Item 099: the crates of the `entry` layer, and each workspace crate with its normal and
/// build dependencies; one message per entry crate and per workspace crate it depends on
/// other than `ENTRY_WORKSPACE_DEPENDENCIES`.
pub fn entry_dependency_violations(
    entry: &std::collections::BTreeSet<String>,
    crates: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
) -> Vec<String> {
    let mut found = Vec::new();
    for name in entry {
        let Some(dependencies) = crates.get(name) else {
            continue;
        };
        for dependency in dependencies {
            if crates.contains_key(dependency)
                && !ENTRY_WORKSPACE_DEPENDENCIES.contains(&dependency.as_str())
            {
                found.push(format!(
                    "`{name}` (layer `entry`) depends on the workspace crate `{dependency}`; an \
                     entry crate depends on `shipmaster-app` and `shipmaster-platform` only (ADR-012, item 099). \
                     Fix: reach it through shipmaster-app's use cases, or make it a dev-dependency if \
                     only tests use it."
                ));
            }
        }
    }
    found
}

/// A word byte of code text: an ASCII letter, digit or `_`, or any byte of a non-ASCII
/// character, so that a slice at a non-word byte is always a character boundary.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii()
}

/// The positions right after each bare `pub` of `code` (and its space): `pub` with no word
/// character before it, then a space, `&`, `[`, `*`, `:`, or a `(` that does not open a
/// restricted visibility (`pub(crate)`, `pub(super)`, `pub(self)`, `pub(in …)`).
fn bare_pub_starts(code: &str) -> Vec<usize> {
    let bytes = code.as_bytes();
    let mut starts = Vec::new();
    for (at, _) in code.match_indices("pub") {
        if at > 0 && bytes.get(at - 1).copied().is_some_and(is_word_byte) {
            continue;
        }
        let rest = &code[at + 3..];
        let bare = match rest.as_bytes().first() {
            Some(b' ' | b'&' | b'[' | b'*' | b':') => true,
            Some(b'(') => !["(crate)", "(super)", "(self)", "(in "]
                .iter()
                .any(|restricted| rest.starts_with(restricted)),
            _ => false,
        };
        if bare {
            starts.push(at + 3 + usize::from(rest.starts_with(' ')));
        }
    }
    starts
}

/// Where the text that starts at `from` ends: the first byte of `stops` outside brackets
/// (`(`, `[`, `{`, and `<` when `angles`, with `->` and `=>` not closing), or the end.
fn extent_end(code: &str, from: usize, stops: &[u8], angles: bool) -> usize {
    let bytes = code.as_bytes();
    let mut depth = 0usize;
    for at in from..bytes.len() {
        let b = bytes[at];
        if depth == 0 && stops.contains(&b) {
            return at;
        }
        match b {
            b'(' | b'[' | b'{' => depth += 1,
            b'<' if angles => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'>' if angles && !(at > 0 && matches!(bytes[at - 1], b'-' | b'=')) => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
    }
    bytes.len()
}

/// The word that starts `text`, empty when none.
fn leading_word(text: &str) -> &str {
    let len = text
        .bytes()
        .position(|b| !is_word_byte(b))
        .unwrap_or(text.len());
    &text[..len]
}

/// Every `use` statement of `code` (a root group too: `use{…}` in code text): its position, whether its visibility is a bare `pub`, and
/// its tree up to its `;`.
fn use_trees(code: &str) -> Vec<(usize, bool, &str)> {
    let bytes = code.as_bytes();
    let public_starts = bare_pub_starts(code);
    let mut trees = Vec::new();
    for (at, _) in code.match_indices("use") {
        if !matches!(bytes.get(at + 3), Some(b' ' | b':' | b'{')) {
            continue;
        }
        let public = public_starts.contains(&at);
        let statement = match at.checked_sub(1).and_then(|before| bytes.get(before)) {
            None | Some(b';' | b'{' | b'}' | b']' | b')') => true,
            Some(b' ') => public,
            _ => false,
        };
        if statement {
            let end = extent_end(code, at + 3, b";", false);
            trees.push((at, public, &code[at + 3..end]));
        }
    }
    trees
}

/// One name a `use` binds: its full path (a leading `::` dropped) and its local name (`None`
/// for a glob, whose path is the part before `::*`).
struct Binding {
    path: String,
    local: Option<String>,
}

impl Binding {
    fn first(&self) -> &str {
        self.path.split("::").next().unwrap_or_default()
    }

    fn last(&self) -> &str {
        self.path.rsplit("::").next().unwrap_or_default()
    }

    fn core(&self) -> bool {
        self.first() == "shipmaster_core"
    }

    fn adapter(&self) -> bool {
        self.first().starts_with("shipmaster_adapter_")
    }

    /// What a `pub use` of this binding re-exports that shipmaster-app may not, if anything.
    fn re_export(&self) -> Option<String> {
        let p = &self.path;
        if !self.core() && !self.adapter() {
            return None;
        }
        let Some(local) = &self.local else {
            return Some(format!("`{p}::*`, a glob"));
        };
        if !p.contains("::") {
            Some(format!("the whole crate `{p}`"))
        } else if self.adapter() {
            Some(format!("`{p}`, an adapter item"))
        } else if local != self.last() {
            Some(format!("`{p}` as `{local}`"))
        } else if !APP_CORE_NAMES.contains(&self.last()) {
            Some(format!("`{p}`"))
        } else {
            None
        }
    }
}

/// The bindings of a `use` tree in code text: groups at any depth, `self`, `as` and globs.
fn use_bindings(tree: &str) -> Vec<Binding> {
    let mut bindings = Vec::new();
    tree_bindings("", tree, &mut bindings);
    bindings
}

/// A `use` statement: its position, whether its visibility is a bare `pub`, and its bindings.
type UseStatement = (usize, bool, Vec<Binding>);

/// A name without its raw-identifier prefix (`r#Git` is `Git`).
fn unraw(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

/// The `use` statements of `code` (position, bare `pub`, bindings), each path whose first
/// segment is a crate alias (`use shipmaster_adapter_notify as notify;`) resolved to the crate's real
/// name, and those aliases (without a raw prefix), each with its crate. An alias resolves
/// through a chain of aliases (`use git as git2; use shipmaster_adapter_git as git;`) in any line
/// order; a chain that loops or ends outside the core and adapter crates names no crate.
fn file_uses(code: &str) -> (Vec<UseStatement>, BTreeMap<String, String>) {
    let mut uses: Vec<UseStatement> = use_trees(code)
        .into_iter()
        .map(|(at, public, tree)| (at, public, use_bindings(tree)))
        .collect();
    let links: BTreeMap<String, String> = uses
        .iter()
        .flat_map(|(_, _, bindings)| bindings)
        .filter(|binding| !binding.path.contains("::"))
        .filter_map(|binding| {
            let local = unraw(binding.local.as_deref()?);
            let target = unraw(&binding.path);
            (local != target).then(|| (local.to_owned(), target.to_owned()))
        })
        .collect();
    let crates: BTreeMap<String, String> = links
        .keys()
        .filter_map(|alias| {
            let mut seen = BTreeSet::from([alias.as_str()]);
            let mut name = links[alias].as_str();
            while let Some(next) = links.get(name) {
                if !seen.insert(name) {
                    return None;
                }
                name = next;
            }
            (name == "shipmaster_core" || name.starts_with("shipmaster_adapter_"))
                .then(|| (alias.clone(), name.to_owned()))
        })
        .collect();
    for binding in uses.iter_mut().flat_map(|(_, _, bindings)| bindings) {
        let first = unraw(binding.first()).to_owned();
        if let Some(real) = crates.get(&first) {
            binding.path = format!("{real}{}", &binding.path[binding.first().len()..]);
        }
    }
    (uses, crates)
}

fn tree_bindings(prefix: &str, tree: &str, bindings: &mut Vec<Binding>) {
    let tree = tree.trim_matches(' ');
    let tree = if prefix.is_empty() {
        tree.trim_start_matches(':')
    } else {
        tree
    };
    let join = |rest: &str| match (prefix.is_empty(), rest.is_empty()) {
        (true, _) => rest.to_owned(),
        (false, true) => prefix.to_owned(),
        (false, false) => format!("{prefix}::{rest}"),
    };
    if let Some(open) = tree.find('{') {
        let inner_prefix = join(tree[..open].trim_end_matches(':'));
        let close = tree
            .rfind('}')
            .filter(|close| *close > open)
            .unwrap_or(tree.len());
        let inner = &tree[open + 1..close];
        let mut at = 0;
        while at < inner.len() {
            let end = extent_end(inner, at, b",", false);
            if !inner[at..end].trim_matches(' ').is_empty() {
                tree_bindings(&inner_prefix, &inner[at..end], bindings);
            }
            at = end + 1;
        }
    } else if let Some(head) = tree.strip_suffix('*') {
        bindings.push(Binding {
            path: join(head.trim_end_matches(':')),
            local: None,
        });
    } else if !tree.is_empty() {
        let (target, alias) = tree
            .split_once(" as ")
            .map_or((tree, None), |(target, alias)| (target, Some(alias)));
        let path = if target == "self" {
            prefix.to_owned()
        } else {
            join(target)
        };
        let last = path.rsplit("::").next().unwrap_or_default().to_owned();
        bindings.push(Binding {
            path,
            local: Some(alias.map_or(last, str::to_owned)),
        });
    }
}

/// The label of the public item or field whose bare `pub` ends at `start`, and the extents of
/// its text that may not name an adapter item; `None` for what this judge does not read. A
/// tuple struct's header is its text before the `(` and its trailing `where` clause after the
/// `)`, so its fields stay out of it.
fn public_item(code: &str, start: usize) -> Option<(String, Vec<(usize, usize)>)> {
    let mut at = start;
    let mut constant = false;
    loop {
        let rest = &code[at..];
        if rest.starts_with("const ") {
            constant = true;
            at += "const ".len();
        } else if rest.starts_with("async ") {
            at += "async ".len();
        } else if rest.starts_with("unsafe ") {
            at += "unsafe ".len();
        } else if rest.starts_with("extern crate ") {
            return None;
        } else if let Some(after) = rest.strip_prefix("extern") {
            at += "extern".len();
            if let Some(abi) = after.strip_prefix('"') {
                at += 1 + abi.find('"').map_or(abi.len(), |close| close + 1);
            }
            at += usize::from(code[at..].starts_with(' '));
        } else {
            break;
        }
    }
    let rest = &code[at..];
    let keyword = leading_word(rest);
    let named = |kind: &str, skip: usize| {
        let name_at = at + keyword.len() + 1 + skip;
        let name = leading_word(&code[name_at..]);
        (format!("the public {kind} `{name}`"), name_at + name.len())
    };
    if !keyword.is_empty() && rest[keyword.len()..].starts_with(' ') {
        match keyword {
            "fn" => {
                let (label, from) = named("function", 0);
                return Some((label, vec![(from, extent_end(code, from, b"{;", true))]));
            }
            "struct" | "union" => {
                let (label, from) = named(keyword, 0);
                let open = extent_end(code, from, b"{(;", true);
                let mut extents = vec![(from, open)];
                if code[open..].starts_with('(') {
                    let after = (extent_end(code, open + 1, b")", false) + 1).min(code.len());
                    extents.push((after, extent_end(code, after, b"{;", true)));
                }
                return Some((label, extents));
            }
            "enum" | "trait" => {
                let (label, from) = named(keyword, 0);
                let open = extent_end(code, from, b"{;", true);
                let end = if code[open..].starts_with('{') {
                    (extent_end(code, open + 1, b"}", false) + 1).min(code.len())
                } else {
                    open
                };
                return Some((label, vec![(from, end)]));
            }
            "static" => {
                let skip = if rest["static ".len()..].starts_with("mut ") {
                    "mut ".len()
                } else {
                    0
                };
                let (label, from) = named("static", skip);
                return Some((label, vec![(from, extent_end(code, from, b";", false))]));
            }
            "use" | "type" | "mod" | "impl" | "macro" => return None,
            _ => {}
        }
    }
    if constant {
        let name = leading_word(rest);
        let from = at + name.len();
        let label = format!("the public constant `{name}`");
        return Some((label, vec![(from, extent_end(code, from, b";", false))]));
    }
    if matches!(keyword, "use" | "type" | "mod") {
        return None;
    }
    let after = &rest[keyword.len()..];
    if !keyword.is_empty() && after.starts_with(':') && !after.starts_with("::") {
        let from = at + keyword.len() + 1;
        let label = format!("the public field `{keyword}`");
        return Some((label, vec![(from, extent_end(code, from, b",)}", true))]));
    }
    let label = "a public tuple field".to_owned();
    Some((label, vec![(at, extent_end(code, at, b",)}", true))]))
}

/// The paths of `text`: runs of word characters joined by `::` (a segment may be a raw
/// identifier, `r#Git`), each with whether it started with `::` (which is dropped, as is a
/// trailing `::`).
fn path_tokens(text: &str) -> Vec<(&str, bool)> {
    let bytes = text.as_bytes();
    let pair = |at: usize| {
        bytes.get(at) == Some(&b':')
            && bytes.get(at + 1) == Some(&b':')
            && bytes.get(at + 2) != Some(&b':')
    };
    let raw_hash = |at: usize| {
        bytes.get(at) == Some(&b'#')
            && at > 0
            && bytes[at - 1] == b'r'
            && (at < 2 || !is_word_byte(bytes[at - 2]))
            && bytes.get(at + 1).copied().is_some_and(is_word_byte)
    };
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if !(is_word_byte(bytes[at]) || pair(at)) {
            at += 1;
            continue;
        }
        let start = at;
        loop {
            if bytes.get(at).copied().is_some_and(is_word_byte) || raw_hash(at) {
                at += 1;
            } else if pair(at) {
                at += 2;
            } else {
                break;
            }
        }
        let token = text[start..at].trim_end_matches(':');
        let rooted = token.starts_with("::");
        let token = token.trim_start_matches(':');
        if !token.is_empty() {
            tokens.push((token, rooted));
        }
    }
    tokens
}

/// The distinct items `text` names, in order: a path that starts with one of `prefixes` (a
/// name inside it is not a second hit), a path whose first segment is one of `aliases` (a
/// crate alias: the whole path), or a path whose first segment is one of `locals` (that
/// segment). A raw identifier (`r#Git`) matches its plain name and is reported as written.
fn named_items(
    text: &str,
    locals: &BTreeSet<String>,
    aliases: &BTreeSet<String>,
    prefixes: &[&str],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (token, rooted) in path_tokens(text) {
        let first = token.split("::").next().unwrap_or_default();
        let hit = if prefixes.iter().any(|prefix| token.starts_with(prefix))
            || (!rooted && aliases.contains(unraw(first)))
        {
            Some(token)
        } else if !rooted && locals.contains(unraw(first)) {
            Some(first)
        } else {
            None
        };
        if let Some(hit) = hit
            && !found.iter().any(|seen| seen == hit)
        {
            found.push(hit.to_owned());
        }
    }
    found
}
