use laravel::prelude::*;
use crate::models::Post;
pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query().with(Post::user).get().await?;
    Ok(Json(posts))
}
