//! # Realtime Audio API
//!
//! This module provides WebSocket-based real-time audio conversations with OpenAI's
//! Realtime API. It enables low-latency, bidirectional audio streaming for voice
//! agent applications.
//!
//! ## Features
//!
//! - **WebSocket Connection**: Direct WebSocket connection to OpenAI's Realtime API
//! - **Server VAD**: Automatic voice activity detection for natural conversations
//! - **Bidirectional Audio**: Send and receive audio in real-time
//! - **Input Transcription**: Optional transcription of user speech
//! - **Multiple Voices**: Support for all OpenAI realtime voices
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use whispr::realtime::{RealtimeClient, RealtimeConfig, RealtimeVoice, ServerEvent};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), whispr::Error> {
//!     // Create a realtime client
//!     let client = RealtimeClient::from_env()?;
//!
//!     // Configure the session
//!     let config = RealtimeConfig::default()
//!         .with_voice(RealtimeVoice::Alloy)
//!         .with_instructions("You are a helpful assistant.");
//!
//!     // Connect and start a session
//!     let mut session = client.connect(config).await?;
//!
//!     // Send audio data (PCM 24kHz, 16-bit, mono)
//!     let audio_bytes: Vec<i16> = vec![0; 4800]; // 200ms of silence
//!     session.send_audio_pcm(&audio_bytes).await?;
//!
//!     // Receive events (audio, transcripts, etc.)
//!     while let Some(event) = session.next_event().await? {
//!         match event {
//!             ServerEvent::ResponseOutputAudioDelta { delta, .. } => {
//!                 // Play the audio delta
//!                 let _ = delta;
//!             }
//!             ServerEvent::ResponseOutputAudioTranscriptDelta { delta, .. } => {
//!                 // Display the transcript
//!                 let _ = delta;
//!             }
//!             _ => {}
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Audio Format
//!
//! The Realtime API uses PCM audio format:
//! - **Sample Rate**: 24,000 Hz
//! - **Bit Depth**: 16-bit signed integers
//! - **Channels**: Mono
//! - **Encoding**: Little-endian
//!
//! Audio data is transmitted as base64-encoded strings over the WebSocket connection.

mod client;
mod config;
mod events;
mod session;

pub use client::{RealtimeClient, RealtimeClientConfig};
pub use config::{
    AudioInputConfig, AudioOutputConfig, RealtimeConfig, RealtimeModel, RealtimeVoice,
    TurnDetectionConfig, TurnDetectionType,
};
pub use events::{
    ClientEvent, ContentPart, ConversationItem, ConversationItemContent, ConversationItemRole,
    ConversationItemStatus, ConversationItemType, InputAudioBufferCommittedEvent,
    InputAudioBufferSpeechStartedEvent, InputAudioBufferSpeechStoppedEvent, RateLimitInfo,
    RealtimeError, RealtimeSession as SessionInfo, ResponseDoneEvent, ServerEvent, Usage,
};
pub use session::{
    decode_audio_delta, decode_audio_delta_f32, encode_audio_f32, encode_audio_pcm, RealtimeSession,
};
