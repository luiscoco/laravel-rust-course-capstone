use crate::ai;
use laravel::http::client;
use serde_json::{Value, json};
pub async fn demo() -> laravel::Result<Value> {
    let response = client::post("https://api.openai.com/v1/responses")
        .token(&ai::key()?)
        .json(json!({"model":ai::model()?,
            "input":"Define a Rust trait.","store":false}))
        .ensure_successful()
        .await?;
    Ok(response.json()?)
}
