//! # Whispr
//!
//! A Rust client for OpenAI's Audio API, providing text-to-speech and speech-to-text functionality.
//!
//! ## Features
//!
//! - **Text-to-Speech**: Convert text to natural-sounding audio using OpenAI's TTS models
//! - **Speech-to-Text**: Transcribe audio files to text using OpenAI's transcription models
//! - **Audio-to-Audio**: Process audio input and generate audio responses
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use whispr::{Client, Voice, TtsModel, AudioFormat};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), whispr::Error> {
//!     let client = Client::new("your-api-key");
//!
//!     // Text-to-Speech
//!     let audio = client
//!         .speech()
//!         .text("Hello, world!")
//!         .voice(Voice::Alloy)
//!         .model(TtsModel::Gpt4oMiniTts)
//!         .generate()
//!         .await?;
//!
//!     // Save to file
//!     std::fs::write("output.mp3", &audio)?;
//!
//!     Ok(())
//! }
//! ```

mod client;
mod error;
mod models;
mod speech;
mod transcription;

// Re-export main types for convenience
pub use client::Client;
pub use error::Error;
pub use models::voice_prompts;
pub use models::{AudioFormat, TranscriptionModel, TranscriptionResponse, TtsModel, Voice};
pub use speech::SpeechBuilder;
pub use transcription::TranscriptionBuilder;

/// Result type alias using the crate's Error type
pub type Result<T> = std::result::Result<T, Error>;
