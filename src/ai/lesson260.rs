use laravel::http::sse::EventStream;
pub async fn answer() -> EventStream {
    EventStream::channel(async |sender| {
        let text = crate::ai::agent("Look up the title of lesson 1.").await?;
        sender.send(text).await?;
        Ok(())
    })
}
