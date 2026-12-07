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

/// A fence's character and length: up to three spaces of indent, then a run of three or
/// more backticks or tildes (CommonMark). Returns the run and what follows it.
fn fence_run(line: &str) -> Option<(char, usize, &str)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let ch = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = rest.len() - rest.trim_start_matches(ch).len();
    (len >= 3).then(|| (ch, len, &rest[len..]))
}

/// Tracks whether a line is inside a code fence. A fence closes only with a line of the
/// same character, at least as long, with nothing after it but spaces.
#[derive(Default)]
struct Fences {
    open: Option<(char, usize)>,
}
impl Fences {
    /// Feeds one line; true when the line is part of a fence (an opener, its content or
    /// its closer), so it is never a heading or a `Lane:` line.
    fn fenced(&mut self, line: &str) -> bool {
        match self.open {
            Some((ch, len)) => {
                if let Some((c, l, after)) = fence_run(line)
                    && c == ch
                    && l >= len
                    && after.trim_matches(' ').is_empty()
                {
                    self.open = None;
                }
                true
            }
            None => match fence_run(line) {
                Some(('`', _, info)) if info.contains('`') => false,
                Some((ch, len, _)) => {
                    self.open = Some((ch, len));
                    true
                }
                None => false,
            },
        }
    }
}

fn parse(id: &str, text: &str) -> Result<ItemSpec, String> {
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .ok_or("no `# ` title line")?
        .trim();
    let title = title.strip_prefix(&format!("Item {id}: ")).unwrap_or(title);

    let mut lane = Lane::Behavior;
    let mut fences = Fences::default();
    for line in text.lines() {
        if fences.fenced(line) {
            continue;
        }
        if line.starts_with("## ") {
            break;
        }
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
    let mut fences = Fences::default();
    for line in text.lines() {
        if !fences.fenced(line) && line.starts_with("## ") {
            if interface.is_some() {
                break;
            }
            if line.starts_with("## Frozen interface") {
                interface = Some(Vec::new());
                continue;
            }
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
        let path = self
            .relative(&file)
            .or_else(|| self.outside(&file))
            .unwrap_or_else(|| shown.clone());
        parse(&id_of(&file), &text)
            .map(|spec| spec.with_path(&path))
            .map_err(|detail| ItemError::Unreadable {
                path: shown,
                detail,
            })
    }
}

impl ItemFiles {
    /// The file's path relative to the project, both canonical, with `/` separators;
    /// `None` when the file is outside the project (or a path is not UTF-8).
    fn relative(&self, file: &Path) -> Option<String> {
        let project = self.project.canonicalize().ok()?;
        let file = file.canonicalize().ok()?;
        let parts = file
            .strip_prefix(&project)
            .ok()?
            .components()
            .map(|part| match part {
                std::path::Component::Normal(name) => name.to_str(),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        (!parts.is_empty()).then(|| parts.join("/"))
    }

    /// The canonical file, absolute, when it is not inside the canonical project (a
    /// symlink under `docs/items` may point outside it); `None` otherwise.
    fn outside(&self, file: &Path) -> Option<String> {
        let project = self.project.canonicalize().ok()?;
        let file = file.canonicalize().ok()?;
        if file.starts_with(&project) {
            return None;
        }
        file.to_str().map(str::to_owned)
    }
}

impl orq_core::PackFiles for ItemFiles {
    fn text(&self, _path: &str) -> Result<Option<String>, orq_core::ToolError> {
        Err(orq_core::ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
    fn env_names(&self) -> Result<Vec<String>, orq_core::ToolError> {
        Err(orq_core::ToolError::Failed {
            what: "stub".into(),
            detail: "stub".into(),
        })
    }
}
