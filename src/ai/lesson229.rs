use crate::ai;
use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;
pub async fn demo() -> laravel::Result<String> {
    let response = client::post("https://api.openai.com/v1/responses")
        .token(&ai::key()?)
        .timeout(10.seconds())
        .json(json!({"model":ai::model()?,"input":"Say hello"}))
        .ensure_successful()
        .await?;
    Ok(response.text().into_owned())
}
