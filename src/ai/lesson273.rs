#[test]
fn lookup_tool_contract() {
    let value = crate::ai::execute_tool("lookup_lesson", r#"{"id":1}"#).unwrap();
    assert_eq!(value["id"], 1);
    assert_eq!(value["title"], "Meet your Rust toolchain");
}
