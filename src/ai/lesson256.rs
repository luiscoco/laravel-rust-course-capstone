use crate::ai;
pub async fn demo() -> laravel::Result<String> {
    let answer = ai::agent("Look up lesson 1 and tell me its title.").await?;
    Ok(answer)
}
