use laravel::http::client::{self, Backoff};
use laravel::prelude::*;
pub async fn demo() -> laravel::Result<String> {
    let response = client::get("https://api.openai.com/v1/models")
        .token(&crate::ai::key()?)
        .retry(2, Backoff::exponential(200.milliseconds()))
        .total_timeout(5.seconds())
        .ensure_successful()
        .await?;
    Ok(response.text().into_owned())
}
