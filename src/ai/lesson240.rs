use laravel::prelude::*;
#[laravel::input]
#[validate(anyone)]
pub struct Question {
    #[validate(required, max_length(500))]
    text: String,
}
pub async fn answer(Valid(q): Valid<Question>) -> laravel::Result<String> {
    let r = crate::ai::responses(serde_json::json!({"input":q.text})).await?;
    Ok(crate::ai::text(&r))
}
