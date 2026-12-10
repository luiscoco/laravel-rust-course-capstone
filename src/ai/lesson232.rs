use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let response = ai::responses(json!({"input":"Define a queue."})).await?;
    Ok(json!({
        "input_tokens":response["usage"]["input_tokens"],
        "output_tokens":response["usage"]["output_tokens"],
        "response_id":response["id"]
    }))
}
