use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let answer = match ai::agent("Find lesson 1.").await {
        Ok(text) => json!({"available":true,"answer":text}),
        Err(_) => json!({"available":false,
            "message":"Tutor temporarily unavailable"}),
    };
    Ok(answer)
}
