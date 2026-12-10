use crate::ai;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let args: ai::LookupArgs = serde_json::from_str(r#"{"id":1}"#)?;
    if !(1..=300).contains(&args.id) {
        return Err(laravel::Error::msg("Invalid lesson ID"));
    }
    Ok(json!({"id":args.id}))
}
