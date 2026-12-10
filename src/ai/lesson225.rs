use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let response = ai::responses(json!({
        "input":"Give one example of a Rust type."
    }))
    .await?;
    let answer = ai::text(&response);
    Ok(answer)
}
