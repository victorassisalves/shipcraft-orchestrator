//! Item 144 RED: the frozen application interface, without behavior.
use shipmaster_core::{Refusal, WaitEnd, Waited};
use std::path::Path;

pub fn wait(
    _file: &Path,
    _typed_file: bool,
    _project: &str,
    _item: &str,
    _after_merge: bool,
    _minutes: u32,
) -> Result<Waited, Refusal> {
    Ok(Waited {
        end: WaitEnd::StillGoing,
        text: String::new(),
    })
}
