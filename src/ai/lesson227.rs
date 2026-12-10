use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let response = ai::responses(json!({
     "input":"Summarize Rust ownership in one sentence.",
     "text":{"format":{"type":"json_schema","name":"summary",
     "strict":true,"schema":{"type":"object",
     "properties":{"summary":{"type":"string"}},
     "required":["summary"],"additionalProperties":false}}}
    }))
    .await?;
    let parsed: Value = serde_json::from_str(&ai::text(&response))?;
    Ok(parsed)
}
