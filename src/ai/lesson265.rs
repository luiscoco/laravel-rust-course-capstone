use laravel::queue::{Queueable, job};
#[derive(Queueable)]
pub struct AnswerQuestion {
    pub question: String,
}
#[job(tries = 2)]
impl AnswerQuestion {
    async fn handle(self) -> laravel::Result<()> {
        let answer = crate::ai::agent(&self.question).await?;
        tracing::info!(characters = answer.len(), "Answer ready");
        Ok(())
    }
}
