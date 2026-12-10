use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let first = ai::responses(json!({
        "input":"My course title is Laravel Rust.","store":true
    }))
    .await?;
    let next = ai::responses(json!({
        "previous_response_id":first["id"],"store":true,
        "input":"What title did I give?"
    }))
    .await?;
    Ok(ai::text(&next))
}
