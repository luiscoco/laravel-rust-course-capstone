use crate::ai;
use serde_json::Value;
pub async fn demo() -> laravel::Result<Value> {
    let result = ai::execute_tool("lookup_lesson", r#"{"id":1}"#)?;
    assert_eq!(result["title"], "Meet your Rust toolchain");
    Ok(result)
}
