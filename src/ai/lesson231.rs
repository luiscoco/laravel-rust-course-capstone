use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let response = ai::responses(json!({
        "input":"Explain Laravel Rust routing.",
        "max_output_tokens":128
    }))
    .await?;
    Ok(json!({"status":response["status"],
        "incomplete":response["incomplete_details"],
        "answer":ai::text(&response)}))
}
