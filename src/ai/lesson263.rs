pub fn approval_current(now: u64, expires_at: u64) -> bool {
    now < expires_at
}
#[test]
fn expiry_is_exclusive() {
    assert!(approval_current(99, 100));
    assert!(!approval_current(100, 100));
}
