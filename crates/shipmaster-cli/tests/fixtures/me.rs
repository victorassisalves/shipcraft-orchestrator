// Item 126: the program's name in tests, in one place. Every test expectation, input and
// helper that names the program (or one of its commands) takes it from `me!()`, which works
// in `concat!`, as a `format!` argument and in `env!(concat!("CARGO_BIN_EXE_", me!()))`.
// Each test crate that needs it pulls this file in with `include!`. Data that only looks like
// the name (`.orq` folders, `<git-dir>/orq/`, `orq-*` schema names, `ORQ_*` variables, the
// `"by"` of an error document, a project called `orq`) stays literal where it is.
#[allow(unused_macros)]
macro_rules! me {
    () => {
        "shipmaster"
    };
}
