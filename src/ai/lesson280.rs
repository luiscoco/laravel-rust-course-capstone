use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let answer = ai::agent("Use the catalog to find the title of lesson 2.").await?;
    Ok(json!({"answer":answer,
        "tool_policy":"read-only lookup_lesson",
        "max_rounds":5}))
}
