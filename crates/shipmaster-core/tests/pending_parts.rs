//! Item 053, criterion 1: POSIX argument quoting and command representation.
include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::{PendingCommand, pending_shell_quote};
#[test]
fn shell_quote_and_command_preserve_arguments() {
    for (arg, want) in [
        ("AZaz09_-./=:,+@%", "AZaz09_-./=:,+@%"),
        ("", "''"),
        ("a b", "'a b'"),
        ("it's", "'it'\\''s'"),
        ("a$b", "'a$b'"),
        ("é", "'é'"),
    ] {
        assert_eq!(pending_shell_quote(arg), want, "argument {arg:?}");
    }
    let argv = [me!(), "run", "/r/p 1", "901", "--queue=/q.toml"];
    let command = PendingCommand::new(&argv);
    assert_eq!(command.argv(), argv);
    assert_eq!(
        command.text(),
        concat!(me!(), " run '/r/p 1' 901 --queue=/q.toml")
    );
}
