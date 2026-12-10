use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let context = "[doc-1] A GET route reads a resource.";
    let response = ai::responses(json!({
     "instructions":"Use only supplied evidence. Cite source IDs. Say when evidence is missing.",
     "input":format!("Evidence:\n{context}\nQuestion: What is GET?")
    }))
    .await?;
    Ok(ai::text(&response))
}
