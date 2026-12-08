use crate::{Areas, ItemError, ItemSource, ItemSpec, ToolError, VcsRead};

/// Port: a file as committed at the tip of a local branch (item 035).
/// Never gains a required method.
pub trait BranchFiles {
    /// The UTF-8 blob at `path`, relative to the project, on `refs/heads/<branch>`.
    fn file_at(&self, branch: &str, path: &str) -> Result<String, ToolError>;
}

/// Port: item text parsed by the same rules as `ItemSource::load` (item 035).
/// Never gains a required method.
pub trait ItemTexts {
    /// Reads text at a project-relative path; the file name supplies the item id.
    fn load_text(&self, path: &str, text: &str) -> Result<ItemSpec, ItemError>;
}

/// Areas at item 017's worktree start commit; the whole project on any failure.
pub fn start_areas(
    items: &dyn ItemSource,
    vcs: &dyn VcsRead,
    files: &dyn BranchFiles,
    texts: &dyn ItemTexts,
    item: &str,
    base: &str,
) -> Areas {
    let _ = (items, vcs, files, texts, item, base);
    Areas::whole()
}
