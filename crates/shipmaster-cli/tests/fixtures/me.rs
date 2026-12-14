// Item 126: the program's name in tests, in one place. Every test expectation, input and
// helper that names the program (or one of its commands) takes it from `me!()`, which works
// in `concat!`, as a `format!` argument and in `env!(concat!("CARGO_BIN_EXE_", me!()))`.
// Each test crate that needs it pulls this file in with `include!`. Item 128: the prefix of
// the JSON schema names (`orq-status` and the others) and the `"by"` of the program's own
// error documents come from `json_name!()`. Data that only looks like the name (`.orq`
// folders, `<git-dir>/orq/`, `ORQ_*` variables, a tool's `"by"`, a project called `orq`)
// stays literal where it is.
#[allow(unused_macros)]
macro_rules! me {
    () => {
        "shipmaster"
    };
}
// Item 128: the prefix of the JSON schema names and the `"by"` of the program's own error
// documents in tests; item 124 flips it to "shipmaster". Usable in `concat!`.
#[allow(unused_macros)]
macro_rules! json_name {
    () => {
        "shipmaster"
    };
}
