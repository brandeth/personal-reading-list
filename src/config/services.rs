use laravel::config::Section;

#[derive(Clone, Section)]
pub struct OpenLibrary {
    #[env("OPEN_LIBRARY_CONTACT")]
    pub contact: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}
