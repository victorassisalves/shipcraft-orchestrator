use shipmaster_core::*;
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
#[test] // AC 7
fn timestamp_exact_utc_roundtrips_clamps_and_rejects_noncanonical_dates() {
    for (millis, text) in [
        (0, "1970-01-01T00:00:00.000Z"),
        (1796565787120, "2026-12-06T14:03:07.120Z"),
        (1835481599999, "2028-02-29T23:59:59.999Z"),
        (253402300799999, "9999-12-31T23:59:59.999Z"),
        (u64::MAX, "9999-12-31T23:59:59.999Z"),
    ] {
        let t = Timestamp::from_unix_millis(millis);
        assert_eq!(t.to_string(), text, "millis {millis}");
        assert_eq!(t.unix_millis(), millis.min(253402300799999), "{millis}");
        assert_eq!(Timestamp::parse(text), Some(t), "{text}");
    }
    for text in [
        "2026-12-06T14:03:07Z",
        "2026-12-06T14:03:07.12Z",
        "2026-12-06T14:03:07.120+00:00",
        "2026-12-06t14:03:07.120Z",
        "2026-12-06T14:03:07.120z",
        "2026-12-06 14:03:07.120Z",
        "2026-02-30T00:00:00.000Z",
        "2027-02-29T00:00:00.000Z",
        "2026-12-06T24:00:00.000Z",
        "2026-12-06T14:60:00.000Z",
        "1969-12-31T23:59:59.999Z",
        "2026-12-06T14:03:07.120Z\n",
        "",
    ] {
        assert_eq!(Timestamp::parse(text), None, "invalid {text:?}");
    }
    assert!(Timestamp::from_unix_millis(1) < Timestamp::from_unix_millis(2));
}
#[test] // AC 8
fn row_types_preserve_constructor_fields_builders_and_trimmed_session_ids() {
    for (result, name) in [
        (AttemptResult::Ok, "ok"),
        (AttemptResult::WrongTest, "wrong_test"),
        (AttemptResult::Refused, "refused"),
        (AttemptResult::Failed, "failed"),
        (AttemptResult::Interrupted, "interrupted"),
    ] {
        assert_eq!(result.name(), name, "{result:?}");
        assert_eq!(AttemptResult::parse(name), Some(result), "{name}");
    }
    for invalid in ["Ok", "done", ""] {
        assert_eq!(AttemptResult::parse(invalid), None, "{invalid:?}");
    }
    for (name, phase) in [("red", Phase::Red), ("green", Phase::Green)] {
        assert_eq!(Phase::parse(name), Some(phase), "{name}");
    }
    for invalid in ["Red", "blue", ""] {
        assert_eq!(Phase::parse(invalid), None, "{invalid:?}");
    }
    let k = AttemptKey::new("002", Phase::Red, 1);
    assert_eq!((k.item(), k.phase(), k.attempt()), ("002", Phase::Red, 1));
    let role = Role {
        agent: "codex".into(),
        model: Some("gpt-6.1-sol".into()),
        effort: Some("medium".into()),
    };
    let t = Timestamp::from_unix_millis(1796565787120);
    let t2 = Timestamp::from_unix_millis(1796565787121);
    let start = AttemptStart::new(k.clone(), &role, t, "none");
    assert_eq!(
        (start.key(), start.role(), start.at(), start.pack()),
        (&k, &role, t, "none")
    );
    assert_eq!((start.red_commit(), start.lock()), (None, None));
    let start = start.with_red_commit(Sha::parse(R).unwrap()).with_lock(L);
    assert_eq!((start.red_commit(), start.lock()), (Sha::parse(R), Some(L)));
    let end = AttemptEnd::new(k.clone(), t, AttemptResult::Refused);
    assert_eq!(
        (end.key(), end.at(), end.result()),
        (&k, t, AttemptResult::Refused)
    );
    assert_eq!(
        (end.exit_code(), end.timed_out(), end.session_id()),
        (None, false, None)
    );
    assert_eq!(
        (end.tokens(), end.cost_usd(), end.red_commit(), end.lock()),
        (Tokens::default(), None, None, None)
    );
    let tokens = Tokens::new(1, 2, 3, 4, 5);
    let end = end
        .with_session(
            &SessionEnd::new(Some(2), true)
                .with_session_id("  s-9 \n")
                .with_tokens(tokens)
                .with_cost_usd(0.5),
        )
        .with_red_commit(Sha::parse(R).unwrap())
        .with_lock(L);
    assert_eq!(
        (end.exit_code(), end.timed_out(), end.session_id()),
        (Some(2), true, Some("s-9"))
    );
    assert_eq!(
        (end.tokens(), end.cost_usd(), end.red_commit(), end.lock()),
        (tokens, Some(0.5), Sha::parse(R), Some(L))
    );
    assert_eq!(
        AttemptEnd::interrupted(&AttemptStart::new(k.clone(), &role, t, "none"), t2),
        AttemptEnd::new(k.clone(), t2, AttemptResult::Interrupted)
    );
    assert_eq!(JournalRow::Start(start).key(), &k);
    assert_eq!(JournalRow::End(end).key(), &k);
    assert_eq!(SessionEnd::new(Some(0), false).session_id(), None);
    assert_eq!(
        SessionEnd::new(Some(0), false)
            .with_session_id("   ")
            .session_id(),
        None
    );
    assert_eq!(
        SessionEnd::new(Some(0), false)
            .with_session_id(" a ")
            .session_id(),
        Some("a")
    );
}
