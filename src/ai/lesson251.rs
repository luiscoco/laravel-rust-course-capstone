use crate::ai;
use serde_json::Value;
pub async fn demo() -> laravel::Result<Value> {
    let tool = ai::lookup_tool();
    assert_eq!(tool["name"], "lookup_lesson");
    Ok(tool)
}
