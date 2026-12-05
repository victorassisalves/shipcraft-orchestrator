use std::path::Path;

pub struct ShipcraftCli {
    _private: (),
}
impl ShipcraftCli {
    pub fn new(project: &Path) -> ShipcraftCli {
        let _ = project;
        Self { _private: () }
    }
    pub fn with_program(project: &Path, program: &Path) -> ShipcraftCli {
        let _ = (project, program);
        Self { _private: () }
    }
}
impl orq_core::ShipcraftRead for ShipcraftCli {
    fn roles(&self) -> Result<Option<orq_core::Roles>, orq_core::ToolError> {
        Err(orq_core::ToolError::Failed {
            what: "RED stub".into(),
            detail: "not implemented".into(),
        })
    }
    fn status(&self) -> Result<orq_core::ProjectStatus, orq_core::ToolError> {
        Err(orq_core::ToolError::Failed {
            what: "RED stub".into(),
            detail: "not implemented".into(),
        })
    }
}
