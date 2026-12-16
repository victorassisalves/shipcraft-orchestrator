use shipmaster_adapter_agent::events;
use shipmaster_core::mask::{MASK, mask};
#[test]
fn events_use_the_core_mask() {
    assert_eq!(events::MASK, MASK);
    for (input, expected) in [
        (
            "test auth::login_works ... FAILED",
            "test auth::login_works ... FAILED",
        ),
        ("https://user:hunter2@host", "https://[masked]@host"),
    ] {
        assert_eq!(events::mask(input, &[]), expected);
        assert_eq!(events::mask(input, &[]), mask(input, &[]));
    }
}
