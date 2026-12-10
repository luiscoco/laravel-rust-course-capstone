use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let input = json!([
        {"role":"user","content":"My course has 300 lessons."},
        {"role":"assistant","content":"Understood."},
        {"role":"user","content":"How many lessons did I say?"}
    ]);
    let response = ai::responses(json!({"input":input})).await?;
    Ok(ai::text(&response))
}
