use super::*;

#[test]
fn truncation_preserves_unicode_boundary() {
    let text = format!("{}émore", "a".repeat(MAX_RESPONSE_BYTES - 1));
    assert!(truncate_if_needed(&text).contains("[TRUNCATED:"));
}
