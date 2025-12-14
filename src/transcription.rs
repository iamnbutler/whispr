//! Speech-to-text (transcription) functionality.
//!
//! This module provides a builder-style API for transcribing audio to text
//! using OpenAI's speech recognition models.

use crate::client::Client;
use crate::models::{
    InputAudioFormat, TimestampGranularity, TranscriptionModel, TranscriptionResponse,
    TranscriptionResponseFormat,
};
use crate::{Error, Result};
use reqwest::multipart::{Form, Part};
use std::path::Path;

/// A builder for speech-to-text (transcription) requests.
///
/// Use [`Client::transcription()`] to create a new builder.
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
///     // Basic usage - transcribe from file
///     let result = client
///         .transcription()
///         .file("audio.mp3")
///         .await?
///         .transcribe()
///         .await?;
///
///     println!("Transcription: {}", result.text);
///
///     // With options
///     let result = client
///         .transcription()
///         .file("audio.mp3")
///         .await?
///         .model(TranscriptionModel::Gpt4oTranscribe)
///         .language("en")
///         .prompt("This is a conversation about technology")
///         .transcribe()
///         .await?;
///
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct TranscriptionBuilder {
    client: Client,
    audio_data: Option<AudioData>,
    model: TranscriptionModel,
    response_format: TranscriptionResponseFormat,
    language: Option<String>,
    prompt: Option<String>,
    temperature: Option<f32>,
    timestamp_granularities: Vec<TimestampGranularity>,
    chunking_strategy: Option<ChunkingStrategy>,
}

/// Internal representation of audio data.
#[derive(Debug, Clone)]
struct AudioData {
    /// The raw audio bytes.
    bytes: Vec<u8>,
    /// The filename (used for MIME type detection).
    filename: String,
    /// The detected or specified MIME type.
    mime_type: String,
}

/// Chunking strategy for audio segmentation.
#[derive(Debug, Clone)]
pub enum ChunkingStrategy {
    /// Automatic chunking with VAD (Voice Activity Detection).
    Auto,
    /// Custom VAD configuration.
    ServerVad {
        /// VAD detection threshold (0.0 to 1.0).
        threshold: Option<f32>,
        /// Padding before speech in milliseconds.
        prefix_padding_ms: Option<u32>,
        /// Silence duration to end segment in milliseconds.
        silence_duration_ms: Option<u32>,
    },
}

impl TranscriptionBuilder {
    /// Creates a new transcription builder.
    pub(crate) fn new(client: Client) -> Self {
        Self {
            client,
            audio_data: None,
            model: TranscriptionModel::default(),
            response_format: TranscriptionResponseFormat::default(),
            language: None,
            prompt: None,
            temperature: None,
            timestamp_granularities: Vec::new(),
            chunking_strategy: None,
        }
    }

    /// Sets the audio file to transcribe from a file path.
    ///
    /// Supported formats: flac, mp3, mp4, mpeg, mpga, m4a, ogg, wav, webm.
    /// File uploads are limited to 25 MB.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the audio file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read or the format is unsupported.
    pub async fn file(mut self, path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = tokio::fs::read(path).await?;

        // Get filename
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("audio.mp3")
            .to_string();

        // Detect MIME type from extension
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("mp3");

        let mime_type = InputAudioFormat::from_extension(extension)
            .map(|f| f.mime_type())
            .unwrap_or("audio/mpeg")
            .to_string();

        self.audio_data = Some(AudioData {
            bytes,
            filename,
            mime_type,
        });

        Ok(self)
    }

    /// Sets the audio data from raw bytes.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The raw audio bytes.
    /// * `filename` - A filename with extension (used for format detection).
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// // Read audio from somewhere
    /// let audio_bytes: Vec<u8> = vec![]; // your audio data
    ///
    /// let result = client
    ///     .transcription()
    ///     .bytes(audio_bytes, "recording.mp3")
    ///     .transcribe()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn bytes(mut self, bytes: impl Into<Vec<u8>>, filename: impl Into<String>) -> Self {
        let filename = filename.into();
        let extension = Path::new(&filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("mp3");

        let mime_type = InputAudioFormat::from_extension(extension)
            .map(|f| f.mime_type())
            .unwrap_or("audio/mpeg")
            .to_string();

        self.audio_data = Some(AudioData {
            bytes: bytes.into(),
            filename,
            mime_type,
        });

        self
    }

    /// Sets the transcription model to use.
    ///
    /// # Arguments
    ///
    /// * `model` - The model to use. Defaults to [`TranscriptionModel::Gpt4oTranscribe`].
    ///
    /// # Available Models
    ///
    /// - [`TranscriptionModel::Gpt4oTranscribe`] - High quality transcription
    /// - [`TranscriptionModel::Gpt4oMiniTranscribe`] - Faster, smaller model
    /// - [`TranscriptionModel::Whisper1`] - Open source Whisper V2 model
    /// - [`TranscriptionModel::Gpt4oTranscribeDiarize`] - Includes speaker labels
    pub fn model(mut self, model: TranscriptionModel) -> Self {
        self.model = model;
        self
    }

    /// Sets the response format for the transcription.
    ///
    /// # Arguments
    ///
    /// * `format` - The response format. Defaults to [`TranscriptionResponseFormat::Json`].
    ///
    /// # Note
    ///
    /// - `gpt-4o-transcribe` and `gpt-4o-mini-transcribe` support `json` or `text` only.
    /// - `gpt-4o-transcribe-diarize` supports `json`, `text`, and `diarized_json`.
    /// - `whisper-1` supports all formats.
    pub fn response_format(mut self, format: TranscriptionResponseFormat) -> Self {
        self.response_format = format;
        self
    }

    /// Sets the language of the input audio.
    ///
    /// Supplying the language in ISO-639-1 format (e.g., "en") improves
    /// accuracy and latency.
    ///
    /// # Arguments
    ///
    /// * `language` - The ISO-639-1 language code.
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// Sets an optional prompt to guide the model's style or continue a previous segment.
    ///
    /// The prompt should match the audio language. This field is not supported
    /// when using `gpt-4o-transcribe-diarize`.
    ///
    /// # Arguments
    ///
    /// * `prompt` - The guiding prompt text.
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    /// Sets the sampling temperature.
    ///
    /// Higher values like 0.8 make output more random, while lower values
    /// like 0.2 make it more focused and deterministic.
    ///
    /// # Arguments
    ///
    /// * `temperature` - A value between 0 and 1.
    pub fn temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    /// Sets the timestamp granularities to include.
    ///
    /// Requires `response_format` to be `verbose_json`. Only available for `whisper-1`.
    ///
    /// # Arguments
    ///
    /// * `granularities` - The granularities to include (word, segment, or both).
    pub fn timestamp_granularities(
        mut self,
        granularities: impl IntoIterator<Item = TimestampGranularity>,
    ) -> Self {
        self.timestamp_granularities = granularities.into_iter().collect();
        self
    }

    /// Sets the chunking strategy for audio segmentation.
    ///
    /// Required for `gpt-4o-transcribe-diarize` when input is longer than 30 seconds.
    ///
    /// # Arguments
    ///
    /// * `strategy` - The chunking strategy to use.
    pub fn chunking_strategy(mut self, strategy: ChunkingStrategy) -> Self {
        self.chunking_strategy = Some(strategy);
        self
    }

    /// Sets automatic chunking strategy (recommended for diarization).
    pub fn auto_chunking(self) -> Self {
        self.chunking_strategy(ChunkingStrategy::Auto)
    }

    /// Validates the builder configuration.
    fn validate(&self) -> Result<()> {
        if self.audio_data.is_none() {
            return Err(Error::MissingField("audio file"));
        }

        // Check file size (25 MB limit)
        if let Some(ref audio) = self.audio_data {
            let size_mb = audio.bytes.len() as f64 / (1024.0 * 1024.0);
            if size_mb > 25.0 {
                return Err(Error::InvalidInput(format!(
                    "Audio file size ({:.1} MB) exceeds maximum of 25 MB",
                    size_mb
                )));
            }
        }

        // Validate temperature
        if let Some(temp) = self.temperature {
            if !(0.0..=1.0).contains(&temp) {
                return Err(Error::InvalidInput(format!(
                    "Temperature {} is out of range (0.0 to 1.0)",
                    temp
                )));
            }
        }

        // Validate prompt with diarization model
        if self.prompt.is_some() && !self.model.supports_prompt() {
            return Err(Error::InvalidInput(
                "Prompt is not supported with gpt-4o-transcribe-diarize".to_string(),
            ));
        }

        // Validate timestamp_granularities with non-whisper models
        if !self.timestamp_granularities.is_empty()
            && !matches!(self.model, TranscriptionModel::Whisper1)
        {
            return Err(Error::InvalidInput(
                "timestamp_granularities is only supported with whisper-1".to_string(),
            ));
        }

        Ok(())
    }

    /// Builds the multipart form for the request.
    fn build_form(&self) -> Result<Form> {
        self.validate()?;

        let audio = self.audio_data.as_ref().unwrap();

        let file_part = Part::bytes(audio.bytes.clone())
            .file_name(audio.filename.clone())
            .mime_str(&audio.mime_type)
            .map_err(|e| Error::InvalidInput(format!("Invalid MIME type: {}", e)))?;

        let mut form = Form::new()
            .part("file", file_part)
            .text("model", self.model.as_str().to_string());

        // Add optional fields
        if self.response_format != TranscriptionResponseFormat::Json {
            form = form.text("response_format", self.response_format.as_str().to_string());
        }

        if let Some(ref language) = self.language {
            form = form.text("language", language.clone());
        }

        if let Some(ref prompt) = self.prompt {
            if self.model.supports_prompt() {
                form = form.text("prompt", prompt.clone());
            }
        }

        if let Some(temp) = self.temperature {
            form = form.text("temperature", temp.to_string());
        }

        // Add timestamp granularities for whisper-1
        for granularity in &self.timestamp_granularities {
            form = form.text(
                "timestamp_granularities[]",
                granularity.as_str().to_string(),
            );
        }

        // Add chunking strategy
        if let Some(ref strategy) = self.chunking_strategy {
            match strategy {
                ChunkingStrategy::Auto => {
                    form = form.text("chunking_strategy", "auto");
                }
                ChunkingStrategy::ServerVad {
                    threshold,
                    prefix_padding_ms,
                    silence_duration_ms,
                } => {
                    // For custom VAD, we need to send a JSON object
                    let mut vad_config = serde_json::Map::new();
                    vad_config.insert("type".to_string(), serde_json::json!("server_vad"));

                    if let Some(t) = threshold {
                        vad_config.insert("threshold".to_string(), serde_json::json!(t));
                    }
                    if let Some(p) = prefix_padding_ms {
                        vad_config.insert("prefix_padding_ms".to_string(), serde_json::json!(p));
                    }
                    if let Some(s) = silence_duration_ms {
                        vad_config.insert("silence_duration_ms".to_string(), serde_json::json!(s));
                    }

                    form = form.text(
                        "chunking_strategy",
                        serde_json::to_string(&vad_config).map_err(|e| {
                            Error::InvalidInput(format!("Failed to serialize VAD config: {}", e))
                        })?,
                    );
                }
            }
        }

        Ok(form)
    }

    /// Transcribes the audio and returns the result.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The audio file is not set
    /// - The audio file exceeds 25 MB
    /// - The configuration is invalid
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
    /// let result = client
    ///     .transcription()
    ///     .file("audio.mp3")
    ///     .await?
    ///     .transcribe()
    ///     .await?;
    ///
    /// println!("Text: {}", result.text);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn transcribe(self) -> Result<TranscriptionResponse> {
        let form = self.build_form()?;
        let url = format!("{}/audio/transcriptions", self.client.base_url());

        let request = self.client.inner.http_client.post(&url).multipart(form);

        let request = self.client.add_headers(request);
        let response = request.send().await?;
        let response = Client::check_response(response).await?;

        // Handle different response formats
        match self.response_format {
            TranscriptionResponseFormat::Text => {
                let text = response.text().await?;
                Ok(TranscriptionResponse {
                    text,
                    usage: None,
                    language: None,
                    duration: None,
                    segments: None,
                    words: None,
                    task: None,
                })
            }
            TranscriptionResponseFormat::Srt | TranscriptionResponseFormat::Vtt => {
                let text = response.text().await?;
                Ok(TranscriptionResponse {
                    text,
                    usage: None,
                    language: None,
                    duration: None,
                    segments: None,
                    words: None,
                    task: None,
                })
            }
            _ => {
                let transcription: TranscriptionResponse = response.json().await?;
                Ok(transcription)
            }
        }
    }

    /// Transcribes the audio with streaming enabled.
    ///
    /// Returns a stream of transcription events as they arrive.
    /// Not supported with `whisper-1`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    /// use futures::StreamExt;
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let mut stream = client
    ///     .transcription()
    ///     .file("audio.mp3")
    ///     .await?
    ///     .transcribe_stream()
    ///     .await?;
    ///
    /// while let Some(event) = stream.next().await {
    ///     match event {
    ///         Ok(event) => println!("Event: {:?}", event),
    ///         Err(e) => eprintln!("Error: {}", e),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn transcribe_stream(
        self,
    ) -> Result<impl futures::Stream<Item = Result<TranscriptionStreamEvent>> + Send> {
        if !self.model.supports_streaming() {
            return Err(Error::InvalidInput(
                "Streaming is not supported with whisper-1".to_string(),
            ));
        }

        let mut form = self.build_form()?;
        form = form.text("stream", "true");

        let url = format!("{}/audio/transcriptions", self.client.base_url());

        let request = self.client.inner.http_client.post(&url).multipart(form);

        let request = self.client.add_headers(request);
        let response = request.send().await?;
        let response = Client::check_response(response).await?;

        let stream = response.bytes_stream();

        Ok(futures::stream::unfold(
            (stream, String::new()),
            |(mut stream, mut buffer)| async move {
                use futures::StreamExt;

                loop {
                    // Try to parse any complete events from the buffer
                    if let Some(event_end) = buffer.find("\n\n") {
                        let event_str = buffer[..event_end].to_string();
                        buffer = buffer[event_end + 2..].to_string();

                        if let Some(event) = parse_sse_event(&event_str) {
                            return Some((Ok(event), (stream, buffer)));
                        }
                        continue;
                    }

                    // Need more data
                    match stream.next().await {
                        Some(Ok(bytes)) => {
                            if let Ok(text) = std::str::from_utf8(&bytes) {
                                buffer.push_str(text);
                            }
                        }
                        Some(Err(e)) => {
                            return Some((Err(Error::Http(e)), (stream, buffer)));
                        }
                        None => return None,
                    }
                }
            },
        ))
    }

    /// Gets the raw text transcription as a string.
    ///
    /// This is a convenience method that returns only the transcribed text.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::Client;
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let text = client
    ///     .transcription()
    ///     .file("audio.mp3")
    ///     .await?
    ///     .text()
    ///     .await?;
    ///
    /// println!("Transcription: {}", text);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn text(mut self) -> Result<String> {
        self.response_format = TranscriptionResponseFormat::Text;
        let result = self.transcribe().await?;
        Ok(result.text)
    }
}

/// Events received during streaming transcription.
#[derive(Debug, Clone)]
pub enum TranscriptionStreamEvent {
    /// A delta of transcribed text.
    TextDelta {
        /// The text that was additionally transcribed.
        delta: String,
        /// Segment ID for diarized transcription.
        segment_id: Option<String>,
    },
    /// A completed segment (diarization only).
    TextSegment {
        /// Segment ID.
        id: String,
        /// Start timestamp in seconds.
        start: f64,
        /// End timestamp in seconds.
        end: f64,
        /// Transcribed text.
        text: String,
        /// Speaker label.
        speaker: Option<String>,
    },
    /// Transcription is complete.
    TextDone {
        /// The complete transcribed text.
        text: String,
    },
}

/// Parses a Server-Sent Events (SSE) event string.
fn parse_sse_event(event_str: &str) -> Option<TranscriptionStreamEvent> {
    let mut event_type = None;
    let mut data = None;

    for line in event_str.lines() {
        if let Some(rest) = line.strip_prefix("event: ") {
            event_type = Some(rest.trim());
        } else if let Some(rest) = line.strip_prefix("data: ") {
            data = Some(rest.trim());
        }
    }

    let data = data?;

    // Skip [DONE] marker
    if data == "[DONE]" {
        return None;
    }

    let json: serde_json::Value = serde_json::from_str(data).ok()?;

    match event_type {
        Some("transcript.text.delta") | None => {
            let event_type_field = json.get("type").and_then(|t| t.as_str());

            match event_type_field {
                Some("transcript.text.delta") => Some(TranscriptionStreamEvent::TextDelta {
                    delta: json
                        .get("delta")
                        .and_then(|d| d.as_str())
                        .unwrap_or("")
                        .to_string(),
                    segment_id: json
                        .get("segment_id")
                        .and_then(|s| s.as_str())
                        .map(String::from),
                }),
                Some("transcript.text.segment") => Some(TranscriptionStreamEvent::TextSegment {
                    id: json
                        .get("id")
                        .and_then(|i| i.as_str())
                        .unwrap_or("")
                        .to_string(),
                    start: json.get("start").and_then(|s| s.as_f64()).unwrap_or(0.0),
                    end: json.get("end").and_then(|e| e.as_f64()).unwrap_or(0.0),
                    text: json
                        .get("text")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string(),
                    speaker: json
                        .get("speaker")
                        .and_then(|s| s.as_str())
                        .map(String::from),
                }),
                Some("transcript.text.done") => Some(TranscriptionStreamEvent::TextDone {
                    text: json
                        .get("text")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string(),
                }),
                _ => {
                    // Try to extract delta from unknown format
                    if let Some(delta) = json.get("delta").and_then(|d| d.as_str()) {
                        Some(TranscriptionStreamEvent::TextDelta {
                            delta: delta.to_string(),
                            segment_id: None,
                        })
                    } else {
                        None
                    }
                }
            }
        }
        Some("transcript.text.segment") => Some(TranscriptionStreamEvent::TextSegment {
            id: json
                .get("id")
                .and_then(|i| i.as_str())
                .unwrap_or("")
                .to_string(),
            start: json.get("start").and_then(|s| s.as_f64()).unwrap_or(0.0),
            end: json.get("end").and_then(|e| e.as_f64()).unwrap_or(0.0),
            text: json
                .get("text")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string(),
            speaker: json
                .get("speaker")
                .and_then(|s| s.as_str())
                .map(String::from),
        }),
        Some("transcript.text.done") => Some(TranscriptionStreamEvent::TextDone {
            text: json
                .get("text")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string(),
        }),
        _ => None,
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
        let builder = TranscriptionBuilder::new(mock_client());
        assert!(builder.audio_data.is_none());
        assert_eq!(builder.model, TranscriptionModel::Gpt4oTranscribe);
        assert_eq!(builder.response_format, TranscriptionResponseFormat::Json);
        assert!(builder.language.is_none());
        assert!(builder.prompt.is_none());
        assert!(builder.temperature.is_none());
    }

    #[test]
    fn test_builder_from_bytes() {
        let builder = TranscriptionBuilder::new(mock_client())
            .bytes(vec![1, 2, 3, 4], "test.mp3")
            .model(TranscriptionModel::Whisper1)
            .language("en")
            .prompt("Test prompt");

        assert!(builder.audio_data.is_some());
        assert_eq!(builder.model, TranscriptionModel::Whisper1);
        assert_eq!(builder.language, Some("en".to_string()));
        assert_eq!(builder.prompt, Some("Test prompt".to_string()));
    }

    #[test]
    fn test_validate_missing_audio() {
        let builder = TranscriptionBuilder::new(mock_client());
        let result = builder.validate();
        assert!(matches!(result, Err(Error::MissingField("audio file"))));
    }

    #[test]
    fn test_validate_temperature_out_of_range() {
        let builder = TranscriptionBuilder::new(mock_client())
            .bytes(vec![1, 2, 3], "test.mp3")
            .temperature(1.5);
        let result = builder.validate();
        assert!(matches!(result, Err(Error::InvalidInput(_))));
    }

    #[test]
    fn test_validate_prompt_with_diarize() {
        let builder = TranscriptionBuilder::new(mock_client())
            .bytes(vec![1, 2, 3], "test.mp3")
            .model(TranscriptionModel::Gpt4oTranscribeDiarize)
            .prompt("Test");
        let result = builder.validate();
        assert!(matches!(result, Err(Error::InvalidInput(_))));
    }

    #[test]
    fn test_validate_success() {
        let builder = TranscriptionBuilder::new(mock_client())
            .bytes(vec![1, 2, 3], "test.mp3")
            .language("en");
        let result = builder.validate();
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_sse_delta_event() {
        let event_str = "event: transcript.text.delta\ndata: {\"type\":\"transcript.text.delta\",\"delta\":\"hello\"}";
        let event = parse_sse_event(event_str);
        assert!(matches!(
            event,
            Some(TranscriptionStreamEvent::TextDelta { delta, .. }) if delta == "hello"
        ));
    }

    #[test]
    fn test_parse_sse_done_event() {
        let event_str =
            "event: transcript.text.done\ndata: {\"type\":\"transcript.text.done\",\"text\":\"hello world\"}";
        let event = parse_sse_event(event_str);
        assert!(matches!(
            event,
            Some(TranscriptionStreamEvent::TextDone { text }) if text == "hello world"
        ));
    }

    #[test]
    fn test_auto_chunking() {
        let builder = TranscriptionBuilder::new(mock_client())
            .bytes(vec![1, 2, 3], "test.mp3")
            .auto_chunking();
        assert!(matches!(
            builder.chunking_strategy,
            Some(ChunkingStrategy::Auto)
        ));
    }
}
