use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let lesson = "Routes match an HTTP method and a path.";
    let response = ai::responses(json!({
     "instructions":"Summarize the supplied lesson text in one sentence.",
     "input":format!("Lesson text:\n{lesson}"),
     "max_output_tokens":100
    }))
    .await?;
    Ok(ai::text(&response))
}
