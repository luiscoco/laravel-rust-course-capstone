use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let response = ai::responses(json!({
        "instructions":"You tutor beginners. Use one short example.",
        "input":"Explain ownership.",
        "max_output_tokens":180
    }))
    .await?;
    Ok(ai::text(&response))
}
