use std::{
    io,
    process::{Command, Output},
    sync::atomic::AtomicBool,
    time::Duration,
};
/// Five minutes.
pub const SHORT_DEADLINE: Duration = Duration::from_secs(5 * 60);
/// Sixty minutes.
pub const LONG_DEADLINE: Duration = Duration::from_secs(60 * 60);
#[derive(Clone, Copy, Debug)]
pub struct Limits<'a> {
    pub deadline: Duration,
    pub cancel: Option<&'a AtomicBool>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    Exited(Output),
    DeadlinePassed { stdout: Vec<u8>, stderr: Vec<u8> },
    Cancelled,
}
pub fn run(
    _command: &mut Command,
    _input: Option<&[u8]>,
    _limits: Limits<'_>,
) -> io::Result<Ended> {
    Err(crate::unsupported())
}
pub fn deadline_detail(_deadline: Duration, _stdout: &[u8], _stderr: &[u8]) -> String {
    String::new()
}
