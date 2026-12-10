pub fn may_write(approved: bool, actor: u64, owner: u64) -> bool {
    approved && actor == owner
}
#[test]
fn approval_is_not_ownership() {
    assert!(!may_write(true, 7, 9));
    assert!(!may_write(false, 7, 7));
}
