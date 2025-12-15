//! WebSocket client for the Realtime API.

use crate::error::Error;

/// Base WebSocket URL for the OpenAI Realtime API.
pub const DEFAULT_REALTIME_URL: &str = "wss://api.openai.com/v1/realtime";

/// Configuration for the Realtime client.
#[derive(Debug, Clone)]
pub struct RealtimeClientConfig {
    /// The OpenAI API key.
    pub api_key: String,
    /// The base WebSocket URL for API requests.
    pub base_url: String,
    /// Optional organization ID.
    pub organization: Option<String>,
    /// Optional project ID.
    pub project: Option<String>,
}

impl RealtimeClientConfig {
    /// Creates a new client configuration with the given API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: DEFAULT_REALTIME_URL.to_string(),
            organization: None,
            project: None,
        }
    }

    /// Sets the base URL for API requests.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the organization ID.
    pub fn with_organization(mut self, organization: impl Into<String>) -> Self {
        self.organization = Some(organization.into());
        self
    }

    /// Sets the project ID.
    pub fn with_project(mut self, project: impl Into<String>) -> Self {
        self.project = Some(project.into());
        self
    }
}

/// A client for interacting with the OpenAI Realtime API.
///
/// This client manages WebSocket connections to the Realtime API for
/// low-latency, bidirectional audio streaming.
///
/// # Example
///
/// ```rust,no_run
/// use whispr::realtime::{RealtimeClient, RealtimeConfig, RealtimeVoice};
///
/// #[tokio::main]
/// async fn main() -> Result<(), whispr::Error> {
///     let client = RealtimeClient::from_env()?;
///
///     let config = RealtimeConfig::default()
///         .with_voice(RealtimeVoice::Alloy)
///         .with_instructions("You are a helpful assistant.");
///
///     let mut session = client.connect(config).await?;
///
///     // Use the session for realtime communication
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct RealtimeClient {
    pub(crate) config: RealtimeClientConfig,
}

impl RealtimeClient {
    /// Creates a new client with the given API key.
    ///
    /// # Arguments
    ///
    /// * `api_key` - Your OpenAI API key.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::realtime::RealtimeClient;
    ///
    /// let client = RealtimeClient::new("sk-...");
    /// ```
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_config(RealtimeClientConfig::new(api_key))
    }

    /// Creates a new client from the `OPENAI_API_KEY` environment variable.
    ///
    /// # Errors
    ///
    /// Returns an error if the environment variable is not set.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::realtime::RealtimeClient;
    ///
    /// let client = RealtimeClient::from_env().expect("OPENAI_API_KEY must be set");
    /// ```
    pub fn from_env() -> Result<Self, Error> {
        let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| {
            Error::InvalidInput("OPENAI_API_KEY environment variable not set".to_string())
        })?;
        Ok(Self::new(api_key))
    }

    /// Creates a new client with the given configuration.
    ///
    /// # Arguments
    ///
    /// * `config` - The client configuration.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use whispr::realtime::RealtimeClient;
    ///
    /// // Use RealtimeClient::new() for simple cases
    /// let client = RealtimeClient::new("sk-...");
    /// ```
    pub fn with_config(config: RealtimeClientConfig) -> Self {
        Self { config }
    }

    /// Returns the base URL for WebSocket connections.
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Returns the API key.
    pub fn api_key(&self) -> &str {
        &self.config.api_key
    }

    /// Connects to the Realtime API and creates a new session.
    ///
    /// # Arguments
    ///
    /// * `config` - The session configuration.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::realtime::{RealtimeClient, RealtimeConfig};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = RealtimeClient::from_env()?;
    ///     let config = RealtimeConfig::default();
    ///
    ///     let session = client.connect(config).await?;
    ///     Ok(())
    /// }
    /// ```
    pub async fn connect(
        &self,
        config: super::config::RealtimeConfig,
    ) -> Result<super::session::RealtimeSession, Error> {
        super::session::RealtimeSession::connect(self.clone(), config).await
    }

    /// Connects to the Realtime API with a specific model.
    ///
    /// # Arguments
    ///
    /// * `model` - The model to use.
    /// * `config` - The session configuration.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::realtime::{RealtimeClient, RealtimeConfig, RealtimeModel};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = RealtimeClient::from_env()?;
    ///     let config = RealtimeConfig::default();
    ///
    ///     let session = client.connect_with_model(
    ///         RealtimeModel::GptRealtime20250828,
    ///         config
    ///     ).await?;
    ///     Ok(())
    /// }
    /// ```
    pub async fn connect_with_model(
        &self,
        model: super::config::RealtimeModel,
        mut config: super::config::RealtimeConfig,
    ) -> Result<super::session::RealtimeSession, Error> {
        config.model = Some(model);
        self.connect(config).await
    }

    /// Builds the WebSocket URL with the model parameter.
    pub(crate) fn build_ws_url(&self, model: &super::config::RealtimeModel) -> String {
        format!("{}?model={}", self.config.base_url, model.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_config_builder() {
        let config = RealtimeClientConfig::new("test-key")
            .with_base_url("wss://custom.api.com/v1/realtime")
            .with_organization("org-123")
            .with_project("proj-456");

        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.base_url, "wss://custom.api.com/v1/realtime");
        assert_eq!(config.organization, Some("org-123".to_string()));
        assert_eq!(config.project, Some("proj-456".to_string()));
    }

    #[test]
    fn test_client_creation() {
        let client = RealtimeClient::new("test-key");
        assert_eq!(client.base_url(), DEFAULT_REALTIME_URL);
        assert_eq!(client.api_key(), "test-key");
    }

    #[test]
    fn test_build_ws_url() {
        use super::super::config::RealtimeModel;

        let client = RealtimeClient::new("test-key");
        let url = client.build_ws_url(&RealtimeModel::GptRealtime);
        assert_eq!(url, "wss://api.openai.com/v1/realtime?model=gpt-realtime");
    }
}
