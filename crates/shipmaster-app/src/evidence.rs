//! The evidence reader of `orq pending` and `orq answer` (items 053 and 066), moved from
//! `shipmaster-cli` (item 080).

use shipmaster_adapter_git::GitCli;
use shipmaster_adapter_item_files::ItemFiles;
use shipmaster_core::{ItemSource, PendingEvidence, Timestamp, ToolError, VcsDirs};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A read error of an evidence file, which `pending_view` treats as no text.
fn read_failed(path: &Path, error: &std::io::Error) -> ToolError {
    ToolError::Failed {
        what: format!("reading {}", path.display()),
        detail: error.to_string(),
    }
}

/// The evidence reader of `orq pending` and `orq answer` (items 053 and 066): metadata,
/// `git rev-parse` and reads of regular files only; it opens no file for writing.
pub(crate) struct EvidenceFiles;
impl PendingEvidence for EvidenceFiles {
    fn modified(&self, path: &Path) -> Option<Timestamp> {
        let meta = std::fs::metadata(path).ok().filter(|meta| meta.is_file())?;
        let since = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(Timestamp::from_unix_millis(
            u64::try_from(since.as_millis()).ok()?,
        ))
    }
    fn head_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError> {
        if !self.is_file(path) {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        File::open(path)
            .and_then(|file| file.take(limit).read_to_end(&mut bytes))
            .map_err(|error| read_failed(path, &error))?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }
    fn tail_text(&self, path: &Path, limit: u64) -> Result<Option<String>, ToolError> {
        if !self.is_file(path) {
            return Ok(None);
        }
        let read = || -> std::io::Result<Vec<u8>> {
            let mut file = File::open(path)?;
            let len = file.metadata()?.len();
            let mut bytes = Vec::new();
            if len <= limit {
                file.read_to_end(&mut bytes)?;
                return Ok(bytes);
            }
            // From the byte before the cut, so a cut at a line start keeps that line whole.
            file.seek(SeekFrom::Start(len - limit - 1))?;
            file.take(limit + 1).read_to_end(&mut bytes)?;
            let keep = bytes
                .iter()
                .position(|b| *b == b'\n')
                .map_or(bytes.len(), |at| at + 1);
            Ok(bytes.split_off(keep))
        };
        let bytes = read().map_err(|error| read_failed(path, &error))?;
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }
    fn common_dir(&self, project: &Path) -> Result<PathBuf, ToolError> {
        GitCli::new(project).common_dir()
    }
    fn item_file(&self, project: &Path, item: &str) -> Option<PathBuf> {
        let spec = ItemFiles::new(project).load(item).ok()?;
        Some(project.join(spec.path()?))
    }
    fn is_file(&self, path: &Path) -> bool {
        std::fs::metadata(path).is_ok_and(|meta| meta.is_file())
    }
}
