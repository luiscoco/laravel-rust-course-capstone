use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let response = ai::responses(json!({
     "instructions":"Reply only rust, laravel, or other.",
     "input":"How do I declare a route?"
    }))
    .await?;
    let label = ai::text(&response).trim().to_lowercase();
    if !["rust", "laravel", "other"].contains(&label.as_str()) {
        return Err(laravel::Error::msg("Invalid category"));
    }
    Ok(label)
}
