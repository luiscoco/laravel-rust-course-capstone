use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let vector = ai::embed("A route matches a method and path.").await?;
    Ok(json!({"dimensions":vector.len(),
        "first_value":vector.first()}))
}
