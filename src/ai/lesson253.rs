use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let denied = ai::execute_tool("delete_all", "{}");
    assert!(denied.is_err());
    Ok(json!({"unknown_tool_rejected":true}))
}
