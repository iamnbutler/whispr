//! Text-to-speech (TTS) functionality.
//!
//! This module provides a builder-style API for converting text to speech
//! using OpenAI's audio generation models.

use crate::client::Client;
use crate::models::{AudioFormat, TtsModel, Voice};
use crate::{Error, Result};
use bytes::Bytes;
use futures::StreamExt;
use serde::Serialize;
use std::path::Path;
use tokio::io::AsyncWriteExt;

/// Request body for the speech endpoint.
#[derive(Debug, Serialize)]
struct SpeechRequest {
    /// The text to generate audio for.
    input: String,
    /// The model to use.
    model: String,
    /// The voice to use.
    voice: String,
    /// Optional instructions for the voice (gpt-4o-mini-tts only).
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,
    /// The output audio format.
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<String>,
    /// The speed of the generated audio (0.25 to 4.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    speed: Option<f32>,
}

/// A builder for text-to-speech requests.
///
/// Use [`Client::speech()`] to create a new builder.
///
/// # Example
///
/// ```rust,no_run
/// use whispr::{Client, Voice, TtsModel, AudioFormat};
///
/// #[tokio::main]
/// async fn main() -> Result<(), whispr::Error> {
///     let client = Client::new("your-api-key");
///
///     // Basic usage
///     let audio = client
///         .speech()
///         .text("Hello, world!")
///         .generate()
///         .await?;
///
///     // With all options
///     let audio = client
///         .speech()
///         .text("Hello, world!")
///         .model(TtsModel::Gpt4oMiniTts)
///         .voice(Voice::Nova)
///         .format(AudioFormat::Wav)
///         .speed(1.25)
///         .instructions("Speak in a warm, friendly tone")
///         .generate()
///         .await?;
///
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct SpeechBuilder {
    client: Client,
    text: Option<String>,
    model: TtsModel,
    voice: Voice,
    format: AudioFormat,
    speed: Option<f32>,
    instructions: Option<String>,
}

impl SpeechBuilder {
    /// Creates a new speech builder.
    pub(crate) fn new(client: Client) -> Self {
        Self {
            client,
            text: None,
            model: TtsModel::default(),
            voice: Voice::default(),
            format: AudioFormat::default(),
            speed: None,
            instructions: None,
        }
    }

    /// Sets the text to convert to speech.
    ///
    /// The maximum length is 4096 characters.
    ///
    /// # Arguments
    ///
    /// * `text` - The text to generate audio for.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Sets the TTS model to use.
    ///
    /// # Arguments
    ///
    /// * `model` - The model to use. Defaults to [`TtsModel::Gpt4oMiniTts`].
    ///
    /// # Available Models
    ///
    /// - [`TtsModel::Gpt4oMiniTts`] - Newest and most capable, supports instructions
    /// - [`TtsModel::Tts1`] - Optimized for speed
    /// - [`TtsModel::Tts1Hd`] - Optimized for quality
    pub fn model(mut self, model: TtsModel) -> Self {
        self.model = model;
        self
    }

    /// Sets the voice to use for speech generation.
    ///
    /// # Arguments
    ///
    /// * `voice` - The voice to use. Defaults to [`Voice::Alloy`].
    ///
    /// Previews of the voices are available in the
    /// [Text to speech guide](https://platform.openai.com/docs/guides/text-to-speech).
    pub fn voice(mut self, voice: Voice) -> Self {
        self.voice = voice;
        self
    }

    /// Sets the output audio format.
    ///
    /// # Arguments
    ///
    /// * `format` - The audio format. Defaults to [`AudioFormat::Mp3`].
    ///
    /// # Available Formats
    ///
    /// - [`AudioFormat::Mp3`] - Good for general use
    /// - [`AudioFormat::Opus`] - Good for internet streaming, low latency
    /// - [`AudioFormat::Aac`] - Preferred by YouTube, Android, iOS
    /// - [`AudioFormat::Flac`] - Lossless compression
    /// - [`AudioFormat::Wav`] - Uncompressed, good for low-latency applications
    /// - [`AudioFormat::Pcm`] - Raw samples at 24kHz, 16-bit signed, low-endian
    pub fn format(mut self, format: AudioFormat) -> Self {
        self.format = format;
        self
    }

    /// Alias for [`format`](Self::format) for consistency with the API.
    pub fn response_format(self, format: AudioFormat) -> Self {
        self.format(format)
    }

    /// Sets the speed of the generated audio.
    ///
    /// # Arguments
    ///
    /// * `speed` - A value from 0.25 to 4.0. Default is 1.0.
    ///
    /// # Panics
    ///
    /// This method will not panic, but [`generate`](Self::generate) will return
    /// an error if the speed is out of range.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = Some(speed);
        self
    }

    /// Sets voice instructions (only works with `gpt-4o-mini-tts`).
    ///
    /// Control the voice of your generated audio with additional instructions.
    /// This does not work with `tts-1` or `tts-1-hd`.
    ///
    /// # Arguments
    ///
    /// * `instructions` - Instructions for how the voice should speak.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, TtsModel};
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let audio = client
    ///     .speech()
    ///     .text("Welcome to our service!")
    ///     .model(TtsModel::Gpt4oMiniTts)
    ///     .instructions("Speak in a warm, professional tone with slight enthusiasm")
    ///     .generate()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Validates the builder configuration.
    fn validate(&self) -> Result<()> {
        // Check that text is provided
        if self.text.is_none() {
            return Err(Error::MissingField("text"));
        }

        let text = self.text.as_ref().unwrap();

        // Check text length
        if text.len() > 4096 {
            return Err(Error::InvalidInput(format!(
                "Text length {} exceeds maximum of 4096 characters",
                text.len()
            )));
        }

        // Check speed range
        if let Some(speed) = self.speed {
            if !(0.25..=4.0).contains(&speed) {
                return Err(Error::InvalidInput(format!(
                    "Speed {} is out of range (0.25 to 4.0)",
                    speed
                )));
            }
        }

        // Warn about instructions with unsupported models
        if self.instructions.is_some() && !self.model.supports_instructions() {
            // We don't error here, but the API will ignore the instructions
            // Could log a warning in the future
        }

        Ok(())
    }

    /// Builds the request body.
    fn build_request(&self) -> Result<SpeechRequest> {
        self.validate()?;

        Ok(SpeechRequest {
            input: self.text.clone().unwrap(),
            model: self.model.as_str().to_string(),
            voice: self.voice.as_str().to_string(),
            instructions: if self.model.supports_instructions() {
                self.instructions.clone()
            } else {
                None
            },
            response_format: Some(self.format.as_str().to_string()),
            speed: self.speed,
        })
    }

    /// Generates the speech audio and returns it as bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The text is not set
    /// - The text exceeds 4096 characters
    /// - The speed is out of range
    /// - The API request fails
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let audio_bytes = client
    ///     .speech()
    ///     .text("Hello, world!")
    ///     .generate()
    ///     .await?;
    ///
    /// std::fs::write("output.mp3", &audio_bytes)?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn generate(self) -> Result<Vec<u8>> {
        let request_body = self.build_request()?;
        let url = format!("{}/audio/speech", self.client.base_url());

        let request = self.client.inner.http_client.post(&url).json(&request_body);

        let request = self.client.add_headers(request);
        let response = request.send().await?;
        let response = Client::check_response(response).await?;

        let bytes = response.bytes().await?;
        Ok(bytes.to_vec())
    }

    /// Generates the speech audio and saves it to a file.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to save the audio file to.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, AudioFormat};
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// client
    ///     .speech()
    ///     .text("Hello, world!")
    ///     .format(AudioFormat::Wav)
    ///     .generate_to_file("output.wav")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn generate_to_file(self, path: impl AsRef<Path>) -> Result<()> {
        let bytes = self.generate().await?;
        tokio::fs::write(path, bytes).await?;
        Ok(())
    }

    /// Generates the speech audio with streaming response.
    ///
    /// This allows you to start processing the audio before the full response
    /// is available, which is useful for real-time playback.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, AudioFormat};
    /// use futures::StreamExt;
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let mut stream = client
    ///     .speech()
    ///     .text("Hello, world!")
    ///     .format(AudioFormat::Wav)  // WAV is good for streaming
    ///     .generate_stream()
    ///     .await?;
    ///
    /// while let Some(chunk) = stream.next().await {
    ///     let bytes = chunk?;
    ///     // Process audio chunk in real-time
    ///     println!("Received {} bytes", bytes.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn generate_stream(
        self,
    ) -> Result<impl futures::Stream<Item = Result<Bytes>> + Send> {
        let request_body = self.build_request()?;
        let url = format!("{}/audio/speech", self.client.base_url());

        let request = self.client.inner.http_client.post(&url).json(&request_body);

        let request = self.client.add_headers(request);
        let response = request.send().await?;
        let response = Client::check_response(response).await?;

        let stream = response.bytes_stream().map(|result| match result {
            Ok(bytes) => Ok(bytes),
            Err(e) => Err(Error::Http(e)),
        });

        Ok(stream)
    }

    /// Generates the speech audio with streaming and writes to a file incrementally.
    ///
    /// This is more memory-efficient for large audio files as it writes chunks
    /// as they arrive rather than buffering the entire response.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to save the audio file to.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, AudioFormat};
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// // Stream a long text directly to file
    /// let long_text = "This is a very long text that will generate a large audio file...";
    ///
    /// client
    ///     .speech()
    ///     .text(long_text)
    ///     .stream_to_file("output.mp3")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn stream_to_file(self, path: impl AsRef<Path>) -> Result<()> {
        let mut stream = self.generate_stream().await?;
        let mut file = tokio::fs::File::create(path).await?;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            file.write_all(&bytes).await?;
        }

        file.flush().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_client() -> Client {
        Client::new("test-key")
    }

    #[test]
    fn test_builder_defaults() {
        let builder = SpeechBuilder::new(mock_client());
        assert!(builder.text.is_none());
        assert_eq!(builder.model, TtsModel::Gpt4oMiniTts);
        assert_eq!(builder.voice, Voice::Alloy);
        assert_eq!(builder.format, AudioFormat::Mp3);
        assert!(builder.speed.is_none());
        assert!(builder.instructions.is_none());
    }

    #[test]
    fn test_builder_chain() {
        let builder = SpeechBuilder::new(mock_client())
            .text("Hello")
            .model(TtsModel::Tts1Hd)
            .voice(Voice::Nova)
            .format(AudioFormat::Wav)
            .speed(1.5)
            .instructions("Be cheerful");

        assert_eq!(builder.text, Some("Hello".to_string()));
        assert_eq!(builder.model, TtsModel::Tts1Hd);
        assert_eq!(builder.voice, Voice::Nova);
        assert_eq!(builder.format, AudioFormat::Wav);
        assert_eq!(builder.speed, Some(1.5));
        assert_eq!(builder.instructions, Some("Be cheerful".to_string()));
    }

    #[test]
    fn test_validate_missing_text() {
        let builder = SpeechBuilder::new(mock_client());
        let result = builder.validate();
        assert!(matches!(result, Err(Error::MissingField("text"))));
    }

    #[test]
    fn test_validate_text_too_long() {
        let long_text = "x".repeat(5000);
        let builder = SpeechBuilder::new(mock_client()).text(long_text);
        let result = builder.validate();
        assert!(matches!(result, Err(Error::InvalidInput(_))));
    }

    #[test]
    fn test_validate_speed_out_of_range() {
        let builder = SpeechBuilder::new(mock_client()).text("Hello").speed(5.0);
        let result = builder.validate();
        assert!(matches!(result, Err(Error::InvalidInput(_))));

        let builder = SpeechBuilder::new(mock_client()).text("Hello").speed(0.1);
        let result = builder.validate();
        assert!(matches!(result, Err(Error::InvalidInput(_))));
    }

    #[test]
    fn test_validate_success() {
        let builder = SpeechBuilder::new(mock_client()).text("Hello").speed(1.5);
        let result = builder.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_build_request() {
        let builder = SpeechBuilder::new(mock_client())
            .text("Hello")
            .model(TtsModel::Gpt4oMiniTts)
            .voice(Voice::Nova)
            .instructions("Be cheerful");

        let request = builder.build_request().unwrap();
        assert_eq!(request.input, "Hello");
        assert_eq!(request.model, "gpt-4o-mini-tts");
        assert_eq!(request.voice, "nova");
        assert_eq!(request.instructions, Some("Be cheerful".to_string()));
    }

    #[test]
    fn test_build_request_strips_instructions_for_tts1() {
        let builder = SpeechBuilder::new(mock_client())
            .text("Hello")
            .model(TtsModel::Tts1)
            .instructions("Be cheerful");

        let request = builder.build_request().unwrap();
        // Instructions should be stripped for tts-1
        assert!(request.instructions.is_none());
    }
}
