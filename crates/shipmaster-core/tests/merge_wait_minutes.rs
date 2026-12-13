//! Item 072: the shared merge-wait value rule.
use shipmaster_core::merge_wait_minutes;

#[test]
fn merge_wait_minutes_reads_one_to_five_digits_up_to_10080() {
    for (text, minutes) in [
        ("0", 0),
        ("5", 5),
        ("060", 60),
        ("00000", 0),
        ("09999", 9999),
        ("10080", 10080),
    ] {
        assert_eq!(merge_wait_minutes(text), Some(minutes), "{text:?}");
    }
}

#[test]
fn merge_wait_minutes_refuses_every_other_text() {
    for text in [
        "", "10081", "99999", "123456", "000000", "-1", "+5", " 5", "5 ", "x", "1_0", "0x10", "٥",
        "５", "�",
    ] {
        assert_eq!(merge_wait_minutes(text), None, "{text:?}");
    }
}
