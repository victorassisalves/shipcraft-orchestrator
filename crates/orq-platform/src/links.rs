//! Guarded paths below a trusted root (item 068, ADR-011).
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
};
#[derive(Debug)]
pub enum Refused {
    Link(String),
    Io(io::Error),
}
impl Refused {
    pub fn detail(&self, _prefix: &str) -> String {
        String::new()
    }
}
impl From<io::Error> for Refused {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
pub fn folders(_root: &Path, _below: &str) -> Result<PathBuf, Refused> {
    Err(Refused::Io(crate::unsupported()))
}
pub fn open(
    _options: &mut OpenOptions,
    _root: &Path,
    _leaf: &str,
    _flags: crate::OpenFlags,
) -> Result<File, Refused> {
    Err(Refused::Io(crate::unsupported()))
}
pub fn real_root(_root: &Path) -> Result<(), String> {
    Err(String::new())
}
pub fn is_loop(_e: &io::Error) -> bool {
    false
}
