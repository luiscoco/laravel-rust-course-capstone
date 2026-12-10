use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};
#[derive(Queueable)]
pub struct TutorFlow {
    pub question: String,
}
#[workflow]
impl TutorFlow {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let answer = run.step("answer", crate::ai::agent(&self.question)).await?;
        tracing::info!(characters = answer.len(), "Step saved");
        Ok(())
    }
}
