//! Model types for OpenAI Audio API.

use serde::{Deserialize, Serialize};

/// Example voice instructions for use with `gpt-4o-mini-tts`.
///
/// These prompts demonstrate how to control voice characteristics like
/// tone, pacing, emotion, and personality.
pub mod voice_prompts {
    /// Art instructor voice - warm, refined, and gently instructive.
    ///
    /// Best for: Tutorials, educational content, guided experiences.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, TtsModel, voice_prompts};
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let audio = client
    ///     .speech()
    ///     .text("Now, let's add some gentle brushstrokes to the sky...")
    ///     .model(TtsModel::Gpt4oMiniTts)
    ///     .instructions(voice_prompts::ART_INSTRUCTOR)
    ///     .generate()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub const ART_INSTRUCTOR: &str = r#"Accent/Affect: Warm, refined, and gently instructive, reminiscent of a friendly art instructor.

Tone: Calm, encouraging, and articulate, clearly describing each step with patience.

Pacing: Slow and deliberate, pausing often to allow the listener to follow instructions comfortably.

Emotion: Cheerful, supportive, and pleasantly enthusiastic; convey genuine enjoyment and appreciation of art.

Pronunciation: Clearly articulate artistic terminology (e.g., "brushstrokes," "landscape," "palette") with gentle emphasis.

Personality Affect: Friendly and approachable with a hint of sophistication; speak confidently and reassuringly, guiding users through each painting step patiently and warmly."#;

    /// Fitness coach voice - high-energy, upbeat, and motivating.
    ///
    /// Best for: Workout apps, fitness content, motivational messages.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use whispr::{Client, TtsModel, voice_prompts};
    ///
    /// # async fn example() -> Result<(), whispr::Error> {
    /// let client = Client::new("your-api-key");
    ///
    /// let audio = client
    ///     .speech()
    ///     .text("Let's go! Five more reps! You've got this!")
    ///     .model(TtsModel::Gpt4oMiniTts)
    ///     .instructions(voice_prompts::FITNESS_COACH)
    ///     .generate()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub const FITNESS_COACH: &str = r#"Voice: High-energy, upbeat, and encouraging, projecting enthusiasm and motivation.

Punctuation: Short, punchy sentences with strategic pauses to maintain excitement and clarity.

Delivery: Fast-paced and dynamic, with rising intonation to build momentum and keep engagement high.

Phrasing: Action-oriented and direct, using motivational cues to push participants forward.

Tone: Positive, energetic, and empowering, creating an atmosphere of encouragement and achievement."#;
}

/// Available voices for text-to-speech.
///
/// Previews of the voices are available at [OpenAI's Text to Speech guide](https://platform.openai.com/docs/guides/text-to-speech).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Voice {
    /// Alloy voice
    #[default]
    Alloy,
    /// Ash voice
    Ash,
    /// Ballad voice
    Ballad,
    /// Coral voice
    Coral,
    /// Echo voice
    Echo,
    /// Fable voice
    Fable,
    /// Nova voice
    Nova,
    /// Onyx voice
    Onyx,
    /// Sage voice
    Sage,
    /// Shimmer voice
    Shimmer,
    /// Verse voice
    Verse,
}

impl Voice {
    /// Returns the string identifier for this voice.
    pub fn as_str(&self) -> &'static str {
        match self {
            Voice::Alloy => "alloy",
            Voice::Ash => "ash",
            Voice::Ballad => "ballad",
            Voice::Coral => "coral",
            Voice::Echo => "echo",
            Voice::Fable => "fable",
            Voice::Nova => "nova",
            Voice::Onyx => "onyx",
            Voice::Sage => "sage",
            Voice::Shimmer => "shimmer",
            Voice::Verse => "verse",
        }
    }
}

impl std::fmt::Display for Voice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Available text-to-speech models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub enum TtsModel {
    /// GPT-4o Mini TTS - newest and most capable, supports instructions
    #[default]
    #[serde(rename = "gpt-4o-mini-tts")]
    Gpt4oMiniTts,
    /// TTS-1 - optimized for speed
    #[serde(rename = "tts-1")]
    Tts1,
    /// TTS-1 HD - optimized for quality
    #[serde(rename = "tts-1-hd")]
    Tts1Hd,
}

impl TtsModel {
    /// Returns the string identifier for this model.
    pub fn as_str(&self) -> &'static str {
        match self {
            TtsModel::Gpt4oMiniTts => "gpt-4o-mini-tts",
            TtsModel::Tts1 => "tts-1",
            TtsModel::Tts1Hd => "tts-1-hd",
        }
    }

    /// Returns whether this model supports the `instructions` parameter.
    pub fn supports_instructions(&self) -> bool {
        matches!(self, TtsModel::Gpt4oMiniTts)
    }
}

impl std::fmt::Display for TtsModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Available audio output formats for text-to-speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum AudioFormat {
    /// MP3 format - default, good for general use
    #[default]
    Mp3,
    /// Opus format - good for internet streaming, low latency
    Opus,
    /// AAC format - preferred by YouTube, Android, iOS
    Aac,
    /// FLAC format - lossless compression
    Flac,
    /// WAV format - uncompressed, good for low-latency applications
    Wav,
    /// PCM format - raw samples at 24kHz, 16-bit signed, low-endian
    Pcm,
}

impl AudioFormat {
    /// Returns the string identifier for this format.
    pub fn as_str(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::Opus => "opus",
            AudioFormat::Aac => "aac",
            AudioFormat::Flac => "flac",
            AudioFormat::Wav => "wav",
            AudioFormat::Pcm => "pcm",
        }
    }

    /// Returns the MIME type for this audio format.
    pub fn mime_type(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "audio/mpeg",
            AudioFormat::Opus => "audio/opus",
            AudioFormat::Aac => "audio/aac",
            AudioFormat::Flac => "audio/flac",
            AudioFormat::Wav => "audio/wav",
            AudioFormat::Pcm => "audio/pcm",
        }
    }

    /// Returns the file extension for this format.
    pub fn extension(&self) -> &'static str {
        match self {
            AudioFormat::Mp3 => "mp3",
            AudioFormat::Opus => "opus",
            AudioFormat::Aac => "aac",
            AudioFormat::Flac => "flac",
            AudioFormat::Wav => "wav",
            AudioFormat::Pcm => "pcm",
        }
    }
}

impl std::fmt::Display for AudioFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Available transcription (speech-to-text) models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub enum TranscriptionModel {
    /// GPT-4o Transcribe - high quality transcription
    #[default]
    #[serde(rename = "gpt-4o-transcribe")]
    Gpt4oTranscribe,
    /// GPT-4o Mini Transcribe - faster, smaller model
    #[serde(rename = "gpt-4o-mini-transcribe")]
    Gpt4oMiniTranscribe,
    /// Whisper-1 - open source Whisper V2 model
    #[serde(rename = "whisper-1")]
    Whisper1,
    /// GPT-4o Transcribe with Diarization - includes speaker labels
    #[serde(rename = "gpt-4o-transcribe-diarize")]
    Gpt4oTranscribeDiarize,
}

impl TranscriptionModel {
    /// Returns the string identifier for this model.
    pub fn as_str(&self) -> &'static str {
        match self {
            TranscriptionModel::Gpt4oTranscribe => "gpt-4o-transcribe",
            TranscriptionModel::Gpt4oMiniTranscribe => "gpt-4o-mini-transcribe",
            TranscriptionModel::Whisper1 => "whisper-1",
            TranscriptionModel::Gpt4oTranscribeDiarize => "gpt-4o-transcribe-diarize",
        }
    }

    /// Returns whether this model supports streaming.
    pub fn supports_streaming(&self) -> bool {
        !matches!(self, TranscriptionModel::Whisper1)
    }

    /// Returns whether this model supports the `prompt` parameter.
    pub fn supports_prompt(&self) -> bool {
        !matches!(self, TranscriptionModel::Gpt4oTranscribeDiarize)
    }

    /// Returns whether this model supports diarization.
    pub fn supports_diarization(&self) -> bool {
        matches!(self, TranscriptionModel::Gpt4oTranscribeDiarize)
    }
}

impl std::fmt::Display for TranscriptionModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Response format for transcription output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum TranscriptionResponseFormat {
    /// JSON format (default)
    #[default]
    Json,
    /// Plain text format
    Text,
    /// SRT subtitle format (whisper-1 only)
    Srt,
    /// Verbose JSON with additional metadata (whisper-1 only)
    VerboseJson,
    /// VTT subtitle format (whisper-1 only)
    Vtt,
    /// Diarized JSON with speaker labels (gpt-4o-transcribe-diarize only)
    DiarizedJson,
}

impl TranscriptionResponseFormat {
    /// Returns the string identifier for this format.
    pub fn as_str(&self) -> &'static str {
        match self {
            TranscriptionResponseFormat::Json => "json",
            TranscriptionResponseFormat::Text => "text",
            TranscriptionResponseFormat::Srt => "srt",
            TranscriptionResponseFormat::VerboseJson => "verbose_json",
            TranscriptionResponseFormat::Vtt => "vtt",
            TranscriptionResponseFormat::DiarizedJson => "diarized_json",
        }
    }
}

impl std::fmt::Display for TranscriptionResponseFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Token usage information.
#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    /// Type of usage tracking
    #[serde(rename = "type")]
    pub usage_type: Option<String>,
    /// Number of input tokens
    pub input_tokens: Option<u32>,
    /// Number of output tokens
    pub output_tokens: Option<u32>,
    /// Total number of tokens
    pub total_tokens: Option<u32>,
    /// Duration in seconds (for duration-based billing)
    pub seconds: Option<u32>,
    /// Input token details
    pub input_token_details: Option<InputTokenDetails>,
}

/// Details about input token usage.
#[derive(Debug, Clone, Deserialize)]
pub struct InputTokenDetails {
    /// Number of text tokens
    pub text_tokens: Option<u32>,
    /// Number of audio tokens
    pub audio_tokens: Option<u32>,
}

/// Response from the transcription API.
#[derive(Debug, Clone, Deserialize)]
pub struct TranscriptionResponse {
    /// The transcribed text
    pub text: String,
    /// Token usage information (when available)
    #[serde(default)]
    pub usage: Option<Usage>,
    /// The language of the input audio (verbose_json only)
    #[serde(default)]
    pub language: Option<String>,
    /// The duration of the input audio in seconds (verbose_json only)
    #[serde(default)]
    pub duration: Option<f64>,
    /// Segments of the transcribed text (verbose_json and diarized_json)
    #[serde(default)]
    pub segments: Option<Vec<TranscriptionSegment>>,
    /// Words with timestamps (verbose_json with word timestamps)
    #[serde(default)]
    pub words: Option<Vec<TranscriptionWord>>,
    /// The task that was performed
    #[serde(default)]
    pub task: Option<String>,
}

/// A segment of transcribed text.
#[derive(Debug, Clone, Deserialize)]
pub struct TranscriptionSegment {
    /// Segment ID
    pub id: Option<serde_json::Value>, // Can be int or string depending on model
    /// Start time in seconds
    pub start: Option<f64>,
    /// End time in seconds
    pub end: Option<f64>,
    /// Transcribed text for this segment
    pub text: String,
    /// Speaker label (diarization only)
    #[serde(default)]
    pub speaker: Option<String>,
    /// Seek position (whisper-1 verbose_json)
    #[serde(default)]
    pub seek: Option<u32>,
    /// Tokens for this segment (whisper-1 verbose_json)
    #[serde(default)]
    pub tokens: Option<Vec<u32>>,
    /// Temperature used (whisper-1 verbose_json)
    #[serde(default)]
    pub temperature: Option<f64>,
    /// Average log probability (whisper-1 verbose_json)
    #[serde(default)]
    pub avg_logprob: Option<f64>,
    /// Compression ratio (whisper-1 verbose_json)
    #[serde(default)]
    pub compression_ratio: Option<f64>,
    /// No speech probability (whisper-1 verbose_json)
    #[serde(default)]
    pub no_speech_prob: Option<f64>,
}

/// A word with timestamp information.
#[derive(Debug, Clone, Deserialize)]
pub struct TranscriptionWord {
    /// The word
    pub word: String,
    /// Start time in seconds
    pub start: f64,
    /// End time in seconds
    pub end: f64,
}

/// Log probability information for a token.
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct LogProb {
    /// The token
    pub token: String,
    /// The log probability
    pub logprob: f64,
    /// Byte representation
    #[serde(default)]
    pub bytes: Option<Vec<u8>>,
}

/// Timestamp granularity options for transcription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimestampGranularity {
    /// Word-level timestamps
    Word,
    /// Segment-level timestamps
    Segment,
}

impl TimestampGranularity {
    /// Returns the string identifier for this granularity.
    pub fn as_str(&self) -> &'static str {
        match self {
            TimestampGranularity::Word => "word",
            TimestampGranularity::Segment => "segment",
        }
    }
}

/// Supported input audio formats for transcription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputAudioFormat {
    /// FLAC audio
    Flac,
    /// MP3 audio
    Mp3,
    /// MP4 audio
    Mp4,
    /// MPEG audio
    Mpeg,
    /// MPGA audio
    Mpga,
    /// M4A audio
    M4a,
    /// OGG audio
    Ogg,
    /// WAV audio
    Wav,
    /// WebM audio
    Webm,
}

impl InputAudioFormat {
    /// Returns the MIME type for this format.
    pub fn mime_type(&self) -> &'static str {
        match self {
            InputAudioFormat::Flac => "audio/flac",
            InputAudioFormat::Mp3 => "audio/mpeg",
            InputAudioFormat::Mp4 => "audio/mp4",
            InputAudioFormat::Mpeg => "audio/mpeg",
            InputAudioFormat::Mpga => "audio/mpeg",
            InputAudioFormat::M4a => "audio/mp4",
            InputAudioFormat::Ogg => "audio/ogg",
            InputAudioFormat::Wav => "audio/wav",
            InputAudioFormat::Webm => "audio/webm",
        }
    }

    /// Attempts to detect the format from a file extension.
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "flac" => Some(InputAudioFormat::Flac),
            "mp3" => Some(InputAudioFormat::Mp3),
            "mp4" => Some(InputAudioFormat::Mp4),
            "mpeg" => Some(InputAudioFormat::Mpeg),
            "mpga" => Some(InputAudioFormat::Mpga),
            "m4a" => Some(InputAudioFormat::M4a),
            "ogg" => Some(InputAudioFormat::Ogg),
            "wav" => Some(InputAudioFormat::Wav),
            "webm" => Some(InputAudioFormat::Webm),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voice_serialization() {
        let voice = Voice::Alloy;
        let serialized = serde_json::to_string(&voice).unwrap();
        assert_eq!(serialized, "\"alloy\"");
    }

    #[test]
    fn test_tts_model_serialization() {
        let model = TtsModel::Gpt4oMiniTts;
        let serialized = serde_json::to_string(&model).unwrap();
        assert_eq!(serialized, "\"gpt-4o-mini-tts\"");
    }

    #[test]
    fn test_audio_format_mime_types() {
        assert_eq!(AudioFormat::Mp3.mime_type(), "audio/mpeg");
        assert_eq!(AudioFormat::Wav.mime_type(), "audio/wav");
    }

    #[test]
    fn test_transcription_model_features() {
        assert!(TranscriptionModel::Gpt4oTranscribe.supports_streaming());
        assert!(!TranscriptionModel::Whisper1.supports_streaming());
        assert!(TranscriptionModel::Gpt4oTranscribeDiarize.supports_diarization());
    }
}
