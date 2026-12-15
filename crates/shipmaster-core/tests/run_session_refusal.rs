use shipmaster_core::run_session_refusal;
#[test]
fn run_session_refusal_names_the_marker_in_three_lines() {
    for marker in ["SHIPMASTER_SESSION", "X_MARK"] {
        assert_eq!(
            run_session_refusal(marker).text(),
            format!(
                "shipmaster refused: shipmaster run does not run inside an agent session that shipmaster started\nWhy: {marker} or ORQ_SESSION is set, and shipmaster sets both in every agent session it starts; a session must not start an item's run\nNext: run shipmaster run from your own shell, outside every agent session; if this shell is not one, run unset {marker} ORQ_SESSION, then run shipmaster run again"
            )
        );
    }
}
