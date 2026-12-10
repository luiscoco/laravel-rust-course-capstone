pub async fn demo() -> laravel::Result<String> {
    let config = laravel::config();
    let settings = config.section::<crate::config::services::Tutor>();
    if settings.key.as_deref().is_none_or(str::is_empty) {
        return Err(laravel::Error::msg("Missing API key"));
    }
    Ok("API key is configured".to_owned())
}
