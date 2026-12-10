use crate::ai;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let topic = "rust";
    let instructions = match topic {
        "rust" => "You explain Rust ownership and types.",
        "web" => "You explain Laravel Rust HTTP behavior.",
        _ => return Err(laravel::Error::msg("Unknown specialist")),
    };
    let response = ai::responses(json!({
        "instructions":instructions,"input":"Explain borrowing."
    }))
    .await?;
    Ok(ai::text(&response))
}
