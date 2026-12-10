use laravel::cache;
use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

fn validate_id(id: &str) -> laravel::Result<()> {
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return Err(laravel::Error::msg(
            "Use a checkpoint ID of 1–64 letters, numbers, hyphens or underscores.",
        ));
    }
    Ok(())
}

#[derive(Queueable)]
struct SaveCheckpoint {
    id: String,
    value: String,
}

#[job(tries = 1)]
impl SaveCheckpoint {
    async fn handle(self) -> laravel::Result<()> {
        let key = format!("production:checkpoint:{}", self.id);
        cache::put(&key, self.value, 10.minutes()).await?;
        tracing::info!(checkpoint = self.id, "Production checkpoint saved");
        Ok(())
    }
}

#[command("course:checkpoint")]
async fn checkpoint(id: String, value: String, console: &mut Console) -> laravel::Result<()> {
    validate_id(&id)?;
    if value.len() > 512 {
        return Err(laravel::Error::msg("Checkpoint values must be at most 512 bytes."));
    }
    SaveCheckpoint { id, value }.dispatch().await?;
    console.success("Checkpoint queued.");
    Ok(())
}

#[command("course:checkpoint-status")]
async fn checkpoint_status(id: String, console: &mut Console) -> laravel::Result<()> {
    validate_id(&id)?;
    let key = format!("production:checkpoint:{id}");
    let value: Option<String> = cache::get(&key).await?;
    console.info(serde_json::to_string(&serde_json::json!({"id":id,"value":value}))?);
    Ok(())
}
