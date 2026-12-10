#[test]
fn out_of_range_id_stays_invalid() {
    let result = crate::ai::execute_tool("lookup_lesson", r#"{"id":301}"#);
    assert!(result.is_err());
}
