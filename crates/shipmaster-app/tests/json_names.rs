//! Item 124: the public JSON names, independent of the shared test-name definition.
use shipmaster_app::json::{refusal_document, usage_document};
use shipmaster_core::{
    ANSWER_SCHEMA, ANSWER_VERSION, ERROR_SCHEMA, ERROR_VERSION, PENDING_SCHEMA, PENDING_VERSION,
    Refusal, STATUS_SCHEMA, STATUS_VERSION, WATCH_SCHEMA, WATCH_VERSION,
};

#[test]
fn every_schema_constant_names_a_shipmaster_document_at_version_1() {
    assert_eq!(
        [
            (STATUS_SCHEMA, STATUS_VERSION),
            (PENDING_SCHEMA, PENDING_VERSION),
            (ANSWER_SCHEMA, ANSWER_VERSION),
            (ERROR_SCHEMA, ERROR_VERSION),
            (WATCH_SCHEMA, WATCH_VERSION),
        ],
        [
            ("shipmaster-status", 1),
            ("shipmaster-pending", 1),
            ("shipmaster-answer", 1),
            ("shipmaster-error", 1),
            ("shipmaster-watch", 1),
        ]
    );
}

#[test]
fn the_programs_own_error_documents_say_by_shipmaster_and_others_keep_their_by() {
    let refusal = refusal_document("status", &Refusal::new("shipmaster", "w", "y", "n"));
    assert_eq!(refusal["schema"], "shipmaster-error");
    assert_eq!(refusal["by"], "shipmaster");
    assert_eq!(refusal["text"], "shipmaster refused: w\nWhy: y\nNext: n");

    let usage = usage_document(
        "status",
        "shipmaster: usage: shipmaster status <file> [--json]",
    );
    assert_eq!(usage["schema"], "shipmaster-error");
    assert_eq!(usage["by"], "shipmaster");
    assert_eq!(usage["code"], "usage");
    assert_eq!(usage["what"], "shipmaster status <file> [--json]");

    for by in ["shipcraft", "git", "gh", "orq"] {
        let text = format!("{by} refused: x\nWhy: a\nNext: c");
        let refusal = Refusal::verbatim(&text).unwrap();
        let document = refusal_document("status", &refusal);
        assert_eq!(document["schema"], "shipmaster-error", "{by}");
        assert_eq!(document["by"], by, "{by}");
    }
}
