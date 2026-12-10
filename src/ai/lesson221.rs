use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let response = ai::responses(json!({
        "input": "Explain a Rust variable in one sentence.",
        "max_output_tokens": 120
    }))
    .await?;
    Ok(response)
}
