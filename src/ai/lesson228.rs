use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    match ai::responses(json!({"input":"Hello"})).await {
        Ok(response) => Ok(ai::text(&response)),
        Err(error) => Err(error),
    }
}
