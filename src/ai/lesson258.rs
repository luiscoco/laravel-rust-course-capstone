use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let result = match ai::execute_tool("lookup_lesson", r#"{"id":999}"#) {
        Ok(value) => value,
        Err(_) => json!({"error":"invalid_tool_request"}),
    };
    Ok(result)
}
