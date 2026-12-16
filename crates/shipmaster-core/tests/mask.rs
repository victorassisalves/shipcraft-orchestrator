use shipmaster_core::mask::{MASK, mask, secret_name};

#[test]
fn values_urls_and_keys_are_masked() {
    assert_eq!(MASK, "[masked]");
    let secrets = ["s3cr3t!!".into(), "1234567".into()];
    for (input, expected) in [
        ("s3cr3t!! 1234567", "[masked] 1234567"),
        (
            "https://user:hunter2@host/path",
            "https://[masked]@host/path",
        ),
        ("https://a@b@host?q=1", "https://[masked]@host?q=1"),
        (
            "https://u:p@host#fragment",
            "https://[masked]@host#fragment",
        ),
        (
            "-----BEGIN RSA PRIVATE KEY-----\nbody\n-----END RSA PRIVATE KEY-----\nFAIL auth::login_works",
            "[masked]\nFAIL auth::login_works",
        ),
        ("-----BEGIN PRIVATE KEY-----\nbody", "[masked]"),
        (
            "tail\n-----END PRIVATE KEY-----\nFAIL case",
            "[masked]\nFAIL case",
        ),
        (
            "-----BEGIN PRIVATE KEY-----\na\n-----END PRIVATE KEY-----\nb\n-----END PRIVATE KEY-----\nafter",
            "[masked]\nafter",
        ),
        ("sk-ant-api03-abcdefghijklmnop", "[masked]"),
        ("aB3dE5gH7jK9mN1pQ3sT5vW7yZ9bC1dE3", "[masked]"),
        ("token=abc123 next", "token=[masked] next"),
        ("token := abc123 next", "token := [masked] next"),
        ("token == 'abc123'", "token == '[masked]'"),
        ("token != abc123", "token != [masked]"),
        ("token => abc123", "token => [masked]"),
        ("Bearer\tabc123 next", "Bearer\t[masked] next"),
        ("Bearer 'abc 123' next", "Bearer '[masked]' next"),
        (
            "Authorization: Basic abc123 next",
            "Authorization: Basic [masked] next",
        ),
        ("auth: Token abc123", "auth: Token [masked]"),
        ("auth: bAsIc abc123", "auth: bAsIc [masked]"),
        ("password: Basic abc123", "password: [masked] [masked]"),
        ("token: Bearer abc123", "token: Bearer [masked]"),
        ("token: Basic=abc123", "token: [masked]"),
        ("passphrase=hello", "passphrase=[masked]"),
        (
            "DB_PASS=hello DB_PWD=world",
            "DB_PASS=[masked] DB_PWD=[masked]",
        ),
        (
            "password: Some(\"hunter2\") next",
            "password: [masked] next",
        ),
        ("password: {token: hunter2} next", "password: [masked] next"),
        ("password: ['one', 'two'] next", "password: [masked] next"),
        (
            "map[Authorization:[Bearer x]]",
            "map[Authorization:[masked]]",
        ),
        ("[token] = abc123", "[token] = [masked]"),
        ("password=b'hunter2' next", "password=[masked] next"),
        ("password=r#\"hunter2\"# next", "password=[masked] next"),
        ("password=br\"hunter2\" next", "password=[masked] next"),
        ("password=\"Xk9!pq(\" next", "password=\"[masked]\" next"),
        ("password=Xk9!pq( next", "password=[masked] next"),
        ("password=\"basic\" next", "password=\"[masked]\" next"),
        ("password=\"a b \\\"c\" next", "password=\"[masked]\" next"),
        (
            r#"\"password\":\"hunter2\" next"#,
            r#"\"password\":\"[masked]\" next"#,
        ),
        ("password=mykey:abc123", "password=[masked]"),
        ("auth: password: hunter2", "auth: [masked] [masked]"),
        ("auth: password:\nhunter2", "auth: [masked]\n[masked]"),
        ("auth: {password: hunter2}", "auth: [masked]"),
        (
            "EMPTY= auth: password: hunter2",
            "EMPTY= auth: [masked] [masked]",
        ),
        ("password: |\n  hunter2", "password: |\n  [masked]"),
        ("password: |-\n  hunter2", "password: |-\n  [masked]"),
        ("password: |+\n  hunter2", "password: |+\n  [masked]"),
        ("password: - hunter2", "password: - [masked]"),
        ("password: + hunter2", "password: + [masked]"),
        (
            "token=abc123, safe; next&tail",
            "token=[masked], safe; next&tail",
        ),
        (
            "password:\rhunter2\rFAIL case",
            "password:\r[masked]\rFAIL case",
        ),
    ] {
        let result = mask(input, &secrets);
        assert_eq!(result, expected, "input: {input:?}");
        assert_eq!(mask(&result, &secrets), result, "idempotence: {input:?}");
    }
    // Prefix and mixed-run thresholds, including each supported provider prefix.
    for prefix in [
        "sk-",
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "glpat-",
        "xoxb-",
        "xoxp-",
        "xoxa-",
        "xoxs-",
        "AKIA",
        "AIza",
        "ASIA",
        "dop_v1_",
    ] {
        let sixteen = format!("{prefix}{}", "a".repeat(16 - prefix.len()));
        assert_eq!(mask(&sixteen, &[]), MASK, "{prefix}");
        assert_eq!(mask(&sixteen[..15], &[]), sixteen[..15]);
    }
    for name in [
        "KEY",
        "token",
        "my_SECRET",
        "password",
        "passwd",
        "credential",
        "authorization",
        "passphrase",
        "DB_PASS",
        "db_pwd",
    ] {
        assert!(secret_name(name), "{name}");
    }
    let begin = "-----BEGIN PRIVATE KEY-----";
    let end = "-----END PRIVATE KEY-----";
    let text = format!("{begin}\nbody\n{end}\nFAIL case");
    assert_eq!(
        mask(&text, &[begin.into(), end.into()]),
        "[masked]\nFAIL case"
    );
    // A supplied value can cover one key's END and the next BEGIN. Both keys still mask.
    let text = format!("{begin}\nfirst\n{end}\n{begin}\nsecond\n{end}\nafter");
    assert_eq!(mask(&text, &[format!("{end}\n{begin}")]), "[masked]\nafter");
}

#[test]
fn names_that_look_like_secrets_stay() {
    for input in [
        "test auth::login_works ... FAILED",
        "my-tokens::session_keys",
        "thread 'auth::token_expires' panicked at tests/auth.rs:12:3:",
        "test_auth.py::TestToken::test_password_is_kept",
        "the_deadline_stops_the_childs_descendants_at_every_depth",
        "commit 3042274a8e0c6f1b2d4e5f60718293a4b5c6d7e8",
        "-----BEGIN CERTIFICATE-----\nshort body\n-----END CERTIFICATE-----",
        "PWD=/work/project\nPASS: ordinary",
        "https://host/path/user@somewhere",
        "shipcraft: output cut: the command wrote 7812 bytes; shown: the first 4096 and the last 40 line(s); all of it: /work/.git/shipcraft/output/hook.log (SHIPCRAFT_OUTPUT=full prints everything)",
        "sk-short",
    ] {
        assert_eq!(mask(input, &[]), input, "{input:?}");
    }
    for name in ["PWD", "PASS", "compass", "ordinary"] {
        assert!(!secret_name(name), "{name}");
    }
}
