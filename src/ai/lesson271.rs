#[tracing::instrument(skip(question))]
pub async fn answer(question: &str) -> laravel::Result<String> {
    let result = crate::ai::agent(question).await?;
    tracing::info!(characters = result.len(), "Run completed");
    Ok(result)
}
