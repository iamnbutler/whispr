//! HTTP client for the OpenAI Audio API.

use crate::error::{ApiErrorResponse, Error};
use crate::speech::SpeechBuilder;
use crate::transcription::TranscriptionBuilder;
use std::sync::Arc;

/// Base URL for the OpenAI API.
pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// Configuration for the Whispr client.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    /// The OpenAI API key.
    pub api_key: String,
    /// The base URL for API requests.
    pub base_url: String,
    /// Optional organization ID.
    pub organization: Option<String>,
    /// Optional project ID.
    pub project: Option<String>,
}

impl ClientConfig {
    /// Creates a new client configuration with the given API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_string(),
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

/// Internal shared state for the client.
#[derive(Debug)]
pub(crate) struct ClientInner {
    /// The HTTP client.
    pub http_client: reqwest::Client,
    /// Client configuration.
    pub config: ClientConfig,
}

/// A client for interacting with the OpenAI Audio API.
///
/// # Example
///
/// ```rust,no_run
/// use whispr::Client;
///
/// #[tokio::main]
/// async fn main() -> Result<(), whispr::Error> {
///     // Create from API key directly
///     let client = Client::new("your-api-key");
///
///     // Or use environment variable
///     let client = Client::from_env()?;
///
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: Arc<ClientInner>,
}

impl Client {
    /// Creates a new client with the given API key.
    ///
    /// # Arguments
    ///
    /// * `api_key` - Your OpenAI API key.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// let client = Client::new("sk-...");
    /// ```
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_config(ClientConfig::new(api_key))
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
    /// use whispr::Client;
    ///
    /// let client = Client::from_env().expect("OPENAI_API_KEY must be set");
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
    /// ```rust,no_run
    /// use whispr::{Client, client::ClientConfig};
    ///
    /// let config = ClientConfig::new("sk-...")
    ///     .with_organization("org-...");
    ///
    /// let client = Client::with_config(config);
    /// ```
    pub fn with_config(config: ClientConfig) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300)) // 5 minute timeout for large audio files
            .build()
            .expect("Failed to create HTTP client");

        Self {
            inner: Arc::new(ClientInner {
                http_client,
                config,
            }),
        }
    }

    /// Creates a new client with a custom HTTP client.
    ///
    /// This is useful if you need custom configuration like proxies or custom TLS settings.
    ///
    /// # Arguments
    ///
    /// * `http_client` - A pre-configured reqwest Client.
    /// * `config` - The client configuration.
    pub fn with_http_client(http_client: reqwest::Client, config: ClientConfig) -> Self {
        Self {
            inner: Arc::new(ClientInner {
                http_client,
                config,
            }),
        }
    }

    /// Returns the base URL for API requests.
    pub fn base_url(&self) -> &str {
        &self.inner.config.base_url
    }

    /// Creates a builder for text-to-speech requests.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, Voice, TtsModel};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = Client::new("your-api-key");
    ///
    ///     let audio = client
    ///         .speech()
    ///         .text("Hello, world!")
    ///         .voice(Voice::Alloy)
    ///         .generate()
    ///         .await?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn speech(&self) -> SpeechBuilder {
        SpeechBuilder::new(self.clone())
    }

    /// Creates a builder for speech-to-text (transcription) requests.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, TranscriptionModel};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = Client::new("your-api-key");
    ///
    ///     let transcription = client
    ///         .transcription()
    ///         .file("audio.mp3")
    ///         .await?
    ///         .transcribe()
    ///         .await?;
    ///
    ///     println!("Transcribed text: {}", transcription.text);
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn transcription(&self) -> TranscriptionBuilder {
        TranscriptionBuilder::new(self.clone())
    }

    /// Convenience method: Convert text to speech audio bytes.
    ///
    /// This is a shortcut for common use cases. For more options, use `speech()`.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to convert to speech.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = Client::new("your-api-key");
    ///     let audio = client.text_to_speech("Hello, world!").await?;
    ///     std::fs::write("output.mp3", &audio)?;
    ///     Ok(())
    /// }
    /// ```
    pub async fn text_to_speech(&self, text: impl Into<String>) -> crate::Result<Vec<u8>> {
        self.speech().text(text).generate().await
    }

    /// Convenience method: Transcribe audio file to text.
    ///
    /// This is a shortcut for common use cases. For more options, use `transcription()`.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the audio file.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = Client::new("your-api-key");
    ///     let result = client.speech_to_text("audio.mp3").await?;
    ///     println!("Transcription: {}", result.text);
    ///     Ok(())
    /// }
    /// ```
    pub async fn speech_to_text(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> crate::Result<crate::TranscriptionResponse> {
        self.transcription().file(path).await?.transcribe().await
    }

    /// Convenience method: Process audio input and generate audio response.
    ///
    /// This transcribes the input audio and then generates speech from the transcription.
    /// Useful for audio-to-audio transformations like voice cloning or audio translation.
    ///
    /// # Arguments
    ///
    /// * `input_path` - Path to the input audio file.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), whispr::Error> {
    ///     let client = Client::new("your-api-key");
    ///     let (transcription, audio) = client.audio_to_audio("input.mp3").await?;
    ///     println!("Transcribed: {}", transcription.text);
    ///     std::fs::write("output.mp3", &audio)?;
    ///     Ok(())
    /// }
    /// ```
    pub async fn audio_to_audio(
        &self,
        input_path: impl AsRef<std::path::Path>,
    ) -> crate::Result<(crate::TranscriptionResponse, Vec<u8>)> {
        // First, transcribe the input audio
        let transcription = self.speech_to_text(input_path).await?;

        // Then, generate speech from the transcription
        let audio = self.text_to_speech(&transcription.text).await?;

        Ok((transcription, audio))
    }

    /// Adds common headers to a request builder.
    pub(crate) fn add_headers(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let mut request = request.header(
            "Authorization",
            format!("Bearer {}", self.inner.config.api_key),
        );

        if let Some(ref org) = self.inner.config.organization {
            request = request.header("OpenAI-Organization", org);
        }

        if let Some(ref project) = self.inner.config.project {
            request = request.header("OpenAI-Project", project);
        }

        request
    }

    /// Checks if a response is an error and returns the appropriate error type.
    pub(crate) async fn check_response(
        response: reqwest::Response,
    ) -> Result<reqwest::Response, Error> {
        if response.status().is_success() {
            Ok(response)
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();

            // Try to parse as API error
            if let Ok(error_response) = serde_json::from_str::<ApiErrorResponse>(&text) {
                Err(error_response.into())
            } else {
                Err(Error::Api {
                    message: format!("HTTP {}: {}", status, text),
                    error_type: None,
                    code: Some(status.as_u16().to_string()),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_config_builder() {
        let config = ClientConfig::new("test-key")
            .with_base_url("https://custom.api.com")
            .with_organization("org-123")
            .with_project("proj-456");

        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.base_url, "https://custom.api.com");
        assert_eq!(config.organization, Some("org-123".to_string()));
        assert_eq!(config.project, Some("proj-456".to_string()));
    }

    #[test]
    fn test_client_creation() {
        let client = Client::new("test-key");
        assert_eq!(client.base_url(), DEFAULT_BASE_URL);
    }

    #[test]
    fn test_client_clone() {
        let client1 = Client::new("test-key");
        let client2 = client1.clone();

        // Both should share the same inner state
        assert!(Arc::ptr_eq(&client1.inner, &client2.inner));
    }
}
