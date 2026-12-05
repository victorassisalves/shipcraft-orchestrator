use std::path::Path;

pub struct ItemFiles {
    _private: (),
}
impl ItemFiles {
    pub fn new(project: &Path) -> ItemFiles {
        let _ = project;
        Self { _private: () }
    }
}
impl orq_core::ItemSource for ItemFiles {
    fn load(&self, item: &str) -> Result<orq_core::ItemSpec, orq_core::ItemError> {
        let _ = item;
        Err(orq_core::ItemError::NotFound {
            item: "RED stub".into(),
        })
    }
}
