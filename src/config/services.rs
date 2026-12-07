use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct OpenAi {
    #[env("OPENAI_API_KEY")]
    pub api_key: Option<String>,
    #[env("OPENAI_MODEL", default = "gpt-6.2-sol")]
    pub model: String,
    #[env("OPENAI_LOG_RAW_RESPONSE", default = false)]
    pub log_raw_response: bool,
}
