use std::{
    fs,
    path::{Path, PathBuf},
};
pub struct Case(pub PathBuf);
impl Case {
    pub fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("orq-platform-{name}-{}", std::process::id()));
        if path.exists() {
            fs::remove_dir_all(&path).unwrap();
        }
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    #[allow(dead_code)] // Process cases only need the folder lifetime.
    pub fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
