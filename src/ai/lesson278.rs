pub fn enabled(is_allowed_tenant: bool, rollout_active: bool) -> bool {
    is_allowed_tenant && rollout_active
}
#[test]
fn rollout_does_not_replace_authorization() {
    assert!(!enabled(false, true));
    assert!(enabled(true, true));
}
