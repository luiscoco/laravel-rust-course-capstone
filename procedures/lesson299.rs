use laravel::prelude::*;
use serde_json::{json, Value};
pub async fn manifest() -> Json<Value> {
    Json(json!({"course":"Laravel Rust","lessons":300,
        "framework":"0.2.0",
        "ai":"HTTP provider adapter + bounded tool loop"}))
}
