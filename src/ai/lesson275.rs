#[test]
fn unregistered_capability_is_rejected() {
    let result = crate::ai::execute_tool("shell", "{}");
    assert!(result.is_err());
}
