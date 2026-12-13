use shipmaster_core::{PermissionMode, Phase, Role, SessionEnd, SessionRequest, Tokens};
use std::path::Path;
use std::time::Duration;
#[test] // AC 5
fn phases_and_request_accessors_preserve_the_callers_values() {
    assert_eq!(Phase::Red.name(), "red");
    assert_eq!(Phase::Green.name(), "green");
    let role = Role {
        agent: "any future agent".into(),
        model: Some(" m ".into()),
        effort: None,
    };
    for phase in [Phase::Red, Phase::Green] {
        let request = SessionRequest::new(
            &role,
            phase,
            Path::new("not canonical/.."),
            " exact\nprompt ",
            Duration::from_millis(42),
        );
        assert_eq!(request.role(), &role);
        assert_eq!(request.phase(), phase);
        assert_eq!(request.dir(), Path::new("not canonical/.."));
        assert_eq!(request.prompt(), " exact\nprompt ");
        assert_eq!(request.timeout(), Duration::from_millis(42));
        assert_eq!(request.permission(), PermissionMode::Auto);
        assert_eq!(
            request.clone().with_permission(PermissionMode::Auto),
            request
        );
    }
}
#[test] // AC 6a
fn session_defaults_and_all_five_token_counters_are_explicit() {
    let end = SessionEnd::new(Some(0), false);
    assert_eq!(end.exit_code(), Some(0));
    assert!(!end.timed_out());
    assert_eq!(end.final_message(), None);
    assert_eq!(end.error(), None);
    assert_eq!(end.cost_usd(), None);
    assert_eq!(end.tokens(), Tokens::default());
    let counts = |t: Tokens| {
        [
            t.input(),
            t.cache_read(),
            t.cache_write(),
            t.output(),
            t.reasoning(),
        ]
    };
    assert_eq!(counts(Tokens::default()), [0; 5]);
    assert_eq!(counts(Tokens::new(1, 2, 3, 4, 5)), [1, 2, 3, 4, 5]);
    let t = Tokens::new(u64::MAX, 7, 8, 9, 10);
    let end = SessionEnd::new(None, true).with_tokens(t);
    assert_eq!(end.tokens(), t);
    assert_eq!(end.exit_code(), None);
    assert!(end.timed_out());
    assert_eq!(
        end.with_tokens(Tokens::default()).tokens(),
        Tokens::default()
    );
}
#[test] // AC 6b
fn session_builders_normalize_and_replace_previous_values() {
    let end = SessionEnd::new(Some(7), true)
        .with_final_message("done\n\n")
        .with_error("  boom \n")
        .with_cost_usd(0.5);
    assert_eq!(end.final_message(), Some("done"));
    assert_eq!(end.error(), Some("boom"));
    assert_eq!(end.cost_usd(), Some(0.5));
    assert_eq!(end.clone().with_final_message("  \n").final_message(), None);
    assert_eq!(
        end.clone().with_final_message("  lead").final_message(),
        Some("  lead")
    );
    for blank in ["", " \n\t"] {
        assert_eq!(end.clone().with_error(blank).error(), None);
    }
    assert_eq!(end.clone().with_error(" second ").error(), Some("second"));
    for value in [f64::NAN, -1.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(end.clone().with_cost_usd(value).cost_usd(), None);
    }
    let replaced = end.with_cost_usd(0.0);
    assert_eq!(replaced.cost_usd(), Some(0.0));
    assert_eq!(replaced.exit_code(), Some(7));
    assert!(replaced.timed_out());
}
