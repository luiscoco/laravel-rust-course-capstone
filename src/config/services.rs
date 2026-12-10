use laravel::config::Section;
#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}
#[derive(Clone, Section)]
pub struct Tutor {
    #[env("OPENAI_API_KEY")]
    pub key: Option<String>,
    #[env("OPENAI_MODEL")]
    pub model: Option<String>,
    #[env("EMBEDDING_MODEL")]
    pub embedding_model: Option<String>,
    #[env("COURSE_API_TOKEN", default = "local-course-token")]
    pub token: String,
}
