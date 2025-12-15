//! WebSocket session management for the Realtime API.
//!
//! This module provides the `RealtimeSession` type which manages an active
//! WebSocket connection to the OpenAI Realtime API.

use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use futures::stream::{SplitSink, SplitStream};
use futures::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::http::Request;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

use crate::error::Error;

use super::client::RealtimeClient;
use super::config::RealtimeConfig;
use super::events::{ClientEvent, ConversationItem, ResponseConfig, ServerEvent};

type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;
type WsSink = SplitSink<WsStream, Message>;
type WsSource = SplitStream<WsStream>;

/// An active Realtime API session over WebSocket.
///
/// This struct manages the WebSocket connection and provides methods for
/// sending audio and receiving events from the Realtime API.
///
/// # Example
///
/// ```rust,no_run
/// use whispr::realtime::{RealtimeClient, RealtimeConfig, ServerEvent};
///
/// #[tokio::main]
/// async fn main() -> Result<(), whispr::Error> {
///     let client = RealtimeClient::from_env()?;
///     let mut session = client.connect(RealtimeConfig::default()).await?;
///
///     // Wait for session to be created
///     if let Some(event) = session.next_event().await? {
///         println!("Received: {:?}", event);
///     }
///
///     // Send some audio
///     let audio_pcm: Vec<i16> = vec![0; 4800]; // 200ms of silence at 24kHz
///     session.send_audio_pcm(&audio_pcm).await?;
///
///     // Commit the audio to trigger a response
///     session.commit_audio().await?;
///
///     Ok(())
/// }
/// ```
pub struct RealtimeSession {
    /// The write half of the WebSocket
    sink: Arc<Mutex<WsSink>>,
    /// The read half of the WebSocket
    source: Arc<Mutex<WsSource>>,
    /// The session configuration
    config: RealtimeConfig,
    /// Session ID (set after session.created event)
    session_id: Option<String>,
    /// Whether the session is connected
    connected: bool,
}

impl RealtimeSession {
    /// Connects to the Realtime API and creates a new session.
    ///
    /// This is typically called via `RealtimeClient::connect()`.
    pub async fn connect(client: RealtimeClient, config: RealtimeConfig) -> Result<Self, Error> {
        let model = config.model.clone().unwrap_or_default();
        let url = client.build_ws_url(&model);

        // Build the WebSocket request with authentication headers
        let request = Request::builder()
            .uri(&url)
            .header("Authorization", format!("Bearer {}", client.api_key()))
            .header("Host", "api.openai.com")
            .header("Connection", "Upgrade")
            .header("Upgrade", "websocket")
            .header("Sec-WebSocket-Version", "13")
            .header(
                "Sec-WebSocket-Key",
                tokio_tungstenite::tungstenite::handshake::client::generate_key(),
            );

        // Add optional headers
        let request = if let Some(ref org) = client.config.organization {
            request.header("OpenAI-Organization", org)
        } else {
            request
        };

        let request = if let Some(ref project) = client.config.project {
            request.header("OpenAI-Project", project)
        } else {
            request
        };

        let request = request
            .body(())
            .map_err(|e| Error::Connection(format!("Failed to build request: {}", e)))?;

        // Connect to WebSocket
        let (ws_stream, _response) = connect_async(request)
            .await
            .map_err(|e| Error::Connection(format!("WebSocket connection failed: {}", e)))?;

        let (sink, source) = ws_stream.split();

        let mut session = Self {
            sink: Arc::new(Mutex::new(sink)),
            source: Arc::new(Mutex::new(source)),
            config: config.clone(),
            session_id: None,
            connected: true,
        };

        // Send session.update to configure the session
        session.update_session(config).await?;

        Ok(session)
    }

    /// Updates the session configuration.
    ///
    /// This sends a `session.update` event to modify the session parameters.
    pub async fn update_session(&mut self, config: RealtimeConfig) -> Result<(), Error> {
        let event = ClientEvent::session_update(&config);
        self.send_event(event).await
    }

    /// Sends a client event over the WebSocket.
    pub async fn send_event(&self, event: ClientEvent) -> Result<(), Error> {
        let json = serde_json::to_string(&event)
            .map_err(|e| Error::Serialization(format!("Failed to serialize event: {}", e)))?;

        let mut sink = self.sink.lock().await;
        sink.send(Message::Text(json.into()))
            .await
            .map_err(|e| Error::Connection(format!("Failed to send event: {}", e)))?;

        Ok(())
    }

    /// Receives the next server event from the WebSocket.
    ///
    /// Returns `None` if the connection is closed.
    pub async fn next_event(&mut self) -> Result<Option<ServerEvent>, Error> {
        let mut source = self.source.lock().await;

        while let Some(msg_result) = source.next().await {
            match msg_result {
                Ok(Message::Text(text)) => {
                    let text_str = text.to_string();
                    let event: ServerEvent = serde_json::from_str(&text_str).map_err(|e| {
                        Error::Serialization(format!(
                            "Failed to parse server event: {} - JSON: {}",
                            e,
                            if text_str.len() > 500 {
                                format!("{}...", &text_str[..500])
                            } else {
                                text_str.clone()
                            }
                        ))
                    })?;

                    // Track session ID if we receive session.created
                    if let ServerEvent::SessionCreated { ref session, .. } = event {
                        self.session_id = session.id.clone();
                    }

                    return Ok(Some(event));
                }
                Ok(Message::Binary(_data)) => {
                    // Binary messages might be used for audio in some cases
                    // For now, we'll skip them as the API uses base64 text
                    continue;
                }
                Ok(Message::Ping(data)) => {
                    // Respond to ping with pong
                    let mut sink = self.sink.lock().await;
                    let _ = sink.send(Message::Pong(data)).await;
                    continue;
                }
                Ok(Message::Pong(_)) => {
                    // Ignore pong messages
                    continue;
                }
                Ok(Message::Close(frame)) => {
                    self.connected = false;
                    if let Some(frame) = frame {
                        return Err(Error::Connection(format!(
                            "WebSocket closed: {} - {}",
                            frame.code, frame.reason
                        )));
                    }
                    return Ok(None);
                }
                Ok(Message::Frame(_)) => {
                    // Raw frame, ignore
                    continue;
                }
                Err(e) => {
                    self.connected = false;
                    return Err(Error::Connection(format!("WebSocket error: {}", e)));
                }
            }
        }

        self.connected = false;
        Ok(None)
    }

    /// Sends raw base64-encoded audio to the input buffer.
    ///
    /// The audio must be in the format specified by the session configuration
    /// (default: PCM 24kHz, 16-bit, mono, little-endian).
    pub async fn send_audio(&self, audio_base64: impl Into<String>) -> Result<(), Error> {
        let event = ClientEvent::audio_append(audio_base64);
        self.send_event(event).await
    }

    /// Sends raw PCM audio bytes to the input buffer.
    ///
    /// The audio should be raw PCM bytes (24kHz, 16-bit, mono, little-endian).
    pub async fn send_audio_bytes(&self, audio_bytes: &[u8]) -> Result<(), Error> {
        let audio_base64 = BASE64.encode(audio_bytes);
        self.send_audio(audio_base64).await
    }

    /// Sends PCM audio samples to the input buffer.
    ///
    /// The samples should be 16-bit signed integers at 24kHz sample rate.
    pub async fn send_audio_pcm(&self, samples: &[i16]) -> Result<(), Error> {
        // Convert i16 samples to little-endian bytes
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.send_audio_bytes(&bytes).await
    }

    /// Sends PCM audio samples as f32 to the input buffer.
    ///
    /// The samples should be floating point values in the range [-1.0, 1.0]
    /// at 24kHz sample rate. They will be converted to 16-bit PCM.
    pub async fn send_audio_f32(&self, samples: &[f32]) -> Result<(), Error> {
        // Convert f32 to i16
        let pcm: Vec<i16> = samples
            .iter()
            .map(|&s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
            .collect();
        self.send_audio_pcm(&pcm).await
    }

    /// Commits the input audio buffer.
    ///
    /// This creates a user message from the audio in the buffer.
    /// In server VAD mode, this is done automatically when speech ends.
    pub async fn commit_audio(&self) -> Result<(), Error> {
        let event = ClientEvent::audio_commit();
        self.send_event(event).await
    }

    /// Clears the input audio buffer.
    pub async fn clear_audio(&self) -> Result<(), Error> {
        let event = ClientEvent::audio_clear();
        self.send_event(event).await
    }

    /// Sends a text message to the conversation.
    pub async fn send_text(&self, text: impl Into<String>) -> Result<(), Error> {
        let item = ConversationItem::user_text(text);
        let event = ClientEvent::create_item(item);
        self.send_event(event).await
    }

    /// Creates a new conversation item.
    pub async fn create_item(&self, item: ConversationItem) -> Result<(), Error> {
        let event = ClientEvent::create_item(item);
        self.send_event(event).await
    }

    /// Triggers a response from the model.
    ///
    /// In server VAD mode, responses are triggered automatically.
    /// Use this in manual mode or to force a response.
    pub async fn create_response(&self) -> Result<(), Error> {
        let event = ClientEvent::create_response();
        self.send_event(event).await
    }

    /// Triggers a response with custom configuration.
    pub async fn create_response_with_config(&self, config: ResponseConfig) -> Result<(), Error> {
        let event = ClientEvent::create_response_with_config(config);
        self.send_event(event).await
    }

    /// Cancels the current response.
    pub async fn cancel_response(&self) -> Result<(), Error> {
        let event = ClientEvent::cancel_response();
        self.send_event(event).await
    }

    /// Sends a function call result.
    pub async fn send_function_result(
        &self,
        call_id: impl Into<String>,
        output: impl Into<String>,
    ) -> Result<(), Error> {
        let item = ConversationItem::function_output(call_id, output);
        let event = ClientEvent::create_item(item);
        self.send_event(event).await?;

        // Trigger a response after providing the function result
        self.create_response().await
    }

    /// Truncates an assistant message's audio.
    ///
    /// This is useful when the user interrupts to synchronize
    /// the server's state with what the user has heard.
    pub async fn truncate_audio(
        &self,
        item_id: impl Into<String>,
        audio_end_ms: u32,
    ) -> Result<(), Error> {
        let event = ClientEvent::ConversationItemTruncate {
            event_id: None,
            item_id: item_id.into(),
            content_index: 0,
            audio_end_ms,
        };
        self.send_event(event).await
    }

    /// Deletes a conversation item.
    pub async fn delete_item(&self, item_id: impl Into<String>) -> Result<(), Error> {
        let event = ClientEvent::ConversationItemDelete {
            event_id: None,
            item_id: item_id.into(),
        };
        self.send_event(event).await
    }

    /// Returns the session ID if available.
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    /// Returns whether the session is still connected.
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Returns the session configuration.
    pub fn config(&self) -> &RealtimeConfig {
        &self.config
    }

    /// Closes the WebSocket connection gracefully.
    pub async fn close(&mut self) -> Result<(), Error> {
        if self.connected {
            let mut sink = self.sink.lock().await;
            sink.close()
                .await
                .map_err(|e| Error::Connection(format!("Failed to close WebSocket: {}", e)))?;
            self.connected = false;
        }
        Ok(())
    }

    /// Creates an event stream that yields server events.
    ///
    /// This returns an async stream of events that can be used
    /// to process events concurrently.
    pub fn event_stream(&self) -> impl futures::Stream<Item = Result<ServerEvent, Error>> + Send {
        let source = self.source.clone();

        async_stream::stream! {
            let mut source = source.lock().await;

            while let Some(msg_result) = source.next().await {
                match msg_result {
                    Ok(Message::Text(text)) => {
                        match serde_json::from_str::<ServerEvent>(&text) {
                            Ok(event) => yield Ok(event),
                            Err(e) => yield Err(Error::Serialization(format!(
                                "Failed to parse event: {}", e
                            ))),
                        }
                    }
                    Ok(Message::Close(_frame)) => {
                        break;
                    }
                    Ok(_) => continue, // Ignore other message types
                    Err(e) => {
                        yield Err(Error::Connection(format!("WebSocket error: {}", e)));
                        break;
                    }
                }
            }
        }
    }
}

impl Drop for RealtimeSession {
    fn drop(&mut self) {
        // Note: We can't do async cleanup in Drop, so we just mark as disconnected
        self.connected = false;
    }
}

/// Decodes base64-encoded PCM audio to i16 samples.
pub fn decode_audio_delta(delta: &str) -> Result<Vec<i16>, Error> {
    let bytes = BASE64
        .decode(delta)
        .map_err(|e| Error::InvalidInput(format!("Invalid base64 audio: {}", e)))?;

    // Convert bytes to i16 samples (little-endian)
    let samples: Vec<i16> = bytes
        .chunks_exact(2)
        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
        .collect();

    Ok(samples)
}

/// Decodes base64-encoded PCM audio to f32 samples.
pub fn decode_audio_delta_f32(delta: &str) -> Result<Vec<f32>, Error> {
    let samples = decode_audio_delta(delta)?;
    Ok(samples
        .iter()
        .map(|&s| s as f32 / i16::MAX as f32)
        .collect())
}

/// Encodes i16 PCM samples to base64.
pub fn encode_audio_pcm(samples: &[i16]) -> String {
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    BASE64.encode(&bytes)
}

/// Encodes f32 samples to base64 PCM.
pub fn encode_audio_f32(samples: &[f32]) -> String {
    let pcm: Vec<i16> = samples
        .iter()
        .map(|&s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
        .collect();
    encode_audio_pcm(&pcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_decode_audio_roundtrip() {
        let original: Vec<i16> = vec![0, 1000, -1000, i16::MAX, i16::MIN];

        let encoded = encode_audio_pcm(&original);
        let decoded = decode_audio_delta(&encoded).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn test_encode_decode_f32_roundtrip() {
        let original: Vec<f32> = vec![0.0, 0.5, -0.5, 1.0, -1.0];

        let encoded = encode_audio_f32(&original);
        let decoded = decode_audio_delta_f32(&encoded).unwrap();

        // Allow for some quantization error due to f32 -> i16 -> f32 conversion
        for (orig, dec) in original.iter().zip(decoded.iter()) {
            assert!((orig - dec).abs() < 0.001, "Mismatch: {} vs {}", orig, dec);
        }
    }
}
