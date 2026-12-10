use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let model = ai::model()?;
    let response = ai::responses(json!({
        "model": model, "input": "What is HTTP GET?"
    }))
    .await?;
    Ok(response)
}
