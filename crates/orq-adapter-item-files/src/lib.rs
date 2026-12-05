//! Adapter: items as Markdown files under `docs/items` (ADR-010), behind the
//! core's `ItemSource` port.

use orq_core::{ItemError, ItemSource, ItemSpec, Lane};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const ITEMS_DIR: &str = "docs/items";

pub struct ItemFiles {
    project: PathBuf,
}
impl ItemFiles {
    pub fn new(project: &Path) -> ItemFiles {
        Self {
            project: project.to_owned(),
        }
    }

    /// The one file `docs/items/item-<id>-*.md`, as a path relative to the project.
    fn find(&self, id: &str) -> Result<String, ItemError> {
        let not_found = || ItemError::NotFound { item: id.into() };
        let entries = match std::fs::read_dir(self.project.join(ITEMS_DIR)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(not_found()),
            Err(e) => {
                return Err(ItemError::Unreadable {
                    path: ITEMS_DIR.into(),
                    detail: e.to_string(),
                });
            }
        };
        let prefix = format!("item-{id}-");
        let mut paths: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().is_file())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.starts_with(&prefix) && name.ends_with(".md"))
            .map(|name| format!("{ITEMS_DIR}/{name}"))
            .collect();
        paths.sort();
        match paths.len() {
            0 => Err(not_found()),
            1 => Ok(paths.remove(0)),
            _ => Err(ItemError::Ambiguous {
                item: id.into(),
                paths,
            }),
        }
    }
}

fn is_path(item: &str) -> bool {
    item.contains('/') || item.ends_with(".md")
}

/// The part of the file name between `item-` and the next `-`, or the file name without `.md`.
fn id_of(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = name.strip_suffix(".md").unwrap_or(&name);
    stem.strip_prefix("item-")
        .and_then(|rest| rest.split_once('-'))
        .map(|(id, _)| id)
        .filter(|id| !id.is_empty())
        .unwrap_or(stem)
        .to_owned()
}

fn is_fence(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("```") || line.starts_with("~~~")
}

fn parse(id: &str, text: &str) -> Result<ItemSpec, String> {
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .ok_or("no `# ` title line")?
        .trim();
    let title = title.strip_prefix(&format!("Item {id}: ")).unwrap_or(title);

    let mut lane = Lane::Behavior;
    for line in text.lines().take_while(|line| !line.starts_with("## ")) {
        if let Some(value) = line.strip_prefix("Lane:") {
            lane = match value.trim().to_ascii_lowercase().as_str() {
                "behavior" => Lane::Behavior,
                "mechanical" => Lane::Mechanical,
                other => {
                    return Err(format!("lane `{other}` is neither behavior nor mechanical"));
                }
            };
            break;
        }
    }

    let mut interface: Option<Vec<&str>> = None;
    let mut fenced = false;
    for line in text.lines() {
        if !fenced && line.starts_with("## ") {
            if interface.is_some() {
                break;
            }
            if line.starts_with("## Frozen interface") {
                interface = Some(Vec::new());
                continue;
            }
        }
        if is_fence(line) {
            fenced = !fenced;
        }
        if let Some(section) = interface.as_mut() {
            section.push(line);
        }
    }
    let interface = interface.map(|lines| lines.join("\n").trim().to_owned());
    Ok(ItemSpec::new(id, title, lane, interface.as_deref()))
}

impl ItemSource for ItemFiles {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        let (shown, file) = if is_path(item) {
            (item.to_owned(), self.project.join(item))
        } else {
            let relative = self.find(item)?;
            let file = self.project.join(&relative);
            (relative, file)
        };
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => {
                return Err(ItemError::NotFound { item: item.into() });
            }
            Err(e) => {
                return Err(ItemError::Unreadable {
                    path: shown,
                    detail: e.to_string(),
                });
            }
        };
        parse(&id_of(&file), &text).map_err(|detail| ItemError::Unreadable {
            path: shown,
            detail,
        })
    }
}
