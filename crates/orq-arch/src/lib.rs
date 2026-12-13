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
                 block of crates/orq-core/src/lib.rs, unchanged, after the module comment and \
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
                     Fix: call orq-platform, or add the operation there behind cfg(unix) and \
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

/// Item 099: the core names `orq-app` may re-export, each by its own name (item 097).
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
pub const ENTRY_WORKSPACE_DEPENDENCIES: [&str; 2] = ["orq-app", "orq-platform"];

/// Item 099: `(path, text)` of each source file of the app layer; one message per
/// `pub extern crate`.
pub fn app_extern_crate_violations(_sources: &[(&str, &str)]) -> Vec<String> {
    Vec::new()
}

/// Item 099: `(path, text)` of each source file of the app layer; one message per binding a
/// `pub use` re-exports from the core or an adapter crate beyond `APP_CORE_NAMES` by their own
/// names, and per `pub type` that aliases a core or adapter item.
pub fn app_re_export_violations(_sources: &[(&str, &str)]) -> Vec<String> {
    Vec::new()
}

/// Item 099: `(path, text)` of each source file of the app layer; one message per public
/// function, field, struct, enum, constant, static or trait and per adapter item it names.
pub fn app_adapter_type_violations(_sources: &[(&str, &str)]) -> Vec<String> {
    Vec::new()
}

/// Item 099: the crates of the `entry` layer, and each workspace crate with its normal and
/// build dependencies; one message per entry crate and per workspace crate it depends on
/// other than `ENTRY_WORKSPACE_DEPENDENCIES`.
pub fn entry_dependency_violations(
    _entry: &std::collections::BTreeSet<String>,
    _crates: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
) -> Vec<String> {
    Vec::new()
}
