use std::time::Duration;

/// Authentication mode for the UpCloud API.
///
/// `Debug` redacts the token and password.
#[derive(Clone)]
pub enum AuthMode {
    /// Bearer token authentication (preferred, `Authorization: Bearer ucat_...`).
    Bearer(String),
    /// HTTP Basic authentication (legacy, `Authorization: Basic <base64>`).
    Basic { username: String, password: String },
}

impl std::fmt::Debug for AuthMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthMode::Bearer(_) => f.write_str("Bearer([REDACTED])"),
            AuthMode::Basic { username, .. } => f
                .debug_struct("Basic")
                .field("username", username)
                .field("password", &"[REDACTED]")
                .finish(),
        }
    }
}

/// Configuration for the UpCloud API client.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub(crate) base_url: String,
    pub(crate) auth: AuthMode,
    pub(crate) timeout: Duration,
}

impl ClientConfig {
    pub fn new(auth: AuthMode) -> Self {
        Self {
            base_url: "https://api.upcloud.com".to_string(),
            auth,
            timeout: Duration::from_secs(30),
        }
    }

    /// Override the base URL (useful for testing or alternative endpoints).
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Override the request timeout.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}
