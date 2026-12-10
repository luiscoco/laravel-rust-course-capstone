use laravel::http::client;
use laravel::stream::TryStreamExt;
use serde_json::json;
pub async fn demo() -> laravel::Result<()> {
    let mut events = client::post("https://api.openai.com/v1/responses")
        .token(&crate::ai::key()?)
        .json(json!({"model":crate::ai::model()?,
            "input":"Explain async briefly.","stream":true}))
        .ensure_successful()
        .stream()
        .await?
        .events();
    while let Some(event) = events.try_next().await? {
        let value: serde_json::Value = event.json()?;
        if value["type"] == "response.completed" {
            break;
        }
    }
    Ok(())
}
