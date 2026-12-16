//! Item 144 RED: the frozen wait interface, without behavior.
use crate::{Clock, Refusal, StatusView, WallClock};
use std::time::Duration;

pub const WAIT_POLL: Duration = Duration::from_secs(5);

pub struct WaitRequest<'a> {
    pub project: &'a str,
    pub item: &'a str,
    pub typed_file: bool,
    pub after_merge: bool,
    pub minutes: u32,
}
pub struct WaitRead {
    pub view: StatusView,
    pub queue_runs: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WaitEnd {
    Done,
    ReadyToMerge,
    NeedsPerson,
    Stopped,
    StillGoing,
}
impl WaitEnd {
    pub fn exit_code(self) -> u8 {
        1
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waited {
    pub end: WaitEnd,
    pub text: String,
}
pub fn wait_loop(
    _request: &WaitRequest<'_>,
    _read: &mut dyn FnMut() -> Result<WaitRead, Refusal>,
    _pr: &dyn Fn(&StatusView) -> Option<u64>,
    _clock: &dyn Clock,
    _wall: &dyn WallClock,
) -> Result<Waited, Refusal> {
    Ok(Waited {
        end: WaitEnd::StillGoing,
        text: String::new(),
    })
}
