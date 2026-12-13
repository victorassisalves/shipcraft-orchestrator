include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::run_session_refusal;

#[test]
fn run_session_refusal_names_the_marker_in_three_lines() {
    let expected = concat!(
        me!(),
        " refused: ",
        me!(),
        " run does not run inside an agent session that ",
        me!(),
        " started\nWhy: ORQ_SESSION is set, and ",
        me!(),
        " sets it in every agent session it starts; a session must not start an item's run\nNext: run ",
        me!(),
        " run from your own shell, outside every agent session; if this shell is not one, run unset ORQ_SESSION, then run ",
        me!(),
        " run again"
    );
    for marker in ["ORQ_SESSION", "X_MARK"] {
        assert_eq!(
            run_session_refusal(marker).text(),
            expected.replace("ORQ_SESSION", marker)
        );
    }
}
