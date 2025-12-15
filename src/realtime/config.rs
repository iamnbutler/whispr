//! Configuration types for the Realtime API.

use serde::{Deserialize, Serialize};

/// Available realtime models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub enum RealtimeModel {
    /// GPT Realtime - the GA model (latest stable)
    #[default]
    #[serde(rename = "gpt-realtime")]
    GptRealtime,

    /// GPT-4o Realtime Preview (2024-12-17)
    #[serde(rename = "gpt-4o-realtime-preview-2024-12-17")]
    Gpt4oRealtimePreview20241217,

    /// GPT-4o Mini Realtime Preview (2024-12-17)
    #[serde(rename = "gpt-4o-mini-realtime-preview-2024-12-17")]
    Gpt4oMiniRealtimePreview20241217,

    /// GPT Realtime (2025-08-28) - latest model
    #[serde(rename = "gpt-realtime-2025-08-28")]
    GptRealtime20250828,
}

impl RealtimeModel {
    /// Returns the string identifier for this model.
    pub fn as_str(&self) -> &'static str {
        match self {
            RealtimeModel::GptRealtime => "gpt-realtime",
            RealtimeModel::Gpt4oRealtimePreview20241217 => "gpt-4o-realtime-preview-2024-12-17",
            RealtimeModel::Gpt4oMiniRealtimePreview20241217 => {
                "gpt-4o-mini-realtime-preview-2024-12-17"
            }
            RealtimeModel::GptRealtime20250828 => "gpt-realtime-2025-08-28",
        }
    }

    /// Returns the context window size for this model.
    pub fn context_window(&self) -> u32 {
        128_000
    }

    /// Returns the max output tokens for this model.
    pub fn max_output_tokens(&self) -> u32 {
        4_096
    }
}

impl std::fmt::Display for RealtimeModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Available voices for the Realtime API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum RealtimeVoice {
    /// Alloy voice - versatile, balanced
    #[default]
    Alloy,
    /// Ash voice
    Ash,
    /// Ballad voice - warm, storytelling
    Ballad,
    /// Coral voice - warm, friendly
    Coral,
    /// Echo voice - deep, authoritative
    Echo,
    /// Marin voice - default for realtime
    Marin,
    /// Sage voice - calm, wise
    Sage,
    /// Shimmer voice - bright, energetic
    Shimmer,
    /// Vale voice
    Vale,
    /// Verse voice - expressive, dramatic
    Verse,
}

impl RealtimeVoice {
    /// Returns the string identifier for this voice.
    pub fn as_str(&self) -> &'static str {
        match self {
            RealtimeVoice::Alloy => "alloy",
            RealtimeVoice::Ash => "ash",
            RealtimeVoice::Ballad => "ballad",
            RealtimeVoice::Coral => "coral",
            RealtimeVoice::Echo => "echo",
            RealtimeVoice::Marin => "marin",
            RealtimeVoice::Sage => "sage",
            RealtimeVoice::Shimmer => "shimmer",
            RealtimeVoice::Vale => "vale",
            RealtimeVoice::Verse => "verse",
        }
    }
}

impl std::fmt::Display for RealtimeVoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Audio format configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioFormat {
    /// The audio format type (e.g., "audio/pcm")
    #[serde(rename = "type")]
    pub format_type: String,
    /// Sample rate in Hz (typically 24000)
    pub rate: u32,
}

impl Default for AudioFormat {
    fn default() -> Self {
        Self {
            format_type: "audio/pcm".to_string(),
            rate: 24000,
        }
    }
}

/// Turn detection type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TurnDetectionType {
    /// Server-side voice activity detection
    #[default]
    ServerVad,
    /// No automatic turn detection (manual commit)
    None,
}

/// Turn detection configuration for Server VAD.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnDetectionConfig {
    /// The type of turn detection
    #[serde(rename = "type")]
    pub detection_type: TurnDetectionType,

    /// Activation threshold for VAD (0.0 to 1.0)
    /// Lower values make VAD more sensitive to speech
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f32>,

    /// Amount of audio to include before speech starts (in milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix_padding_ms: Option<u32>,

    /// Duration of silence to detect end of speech (in milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_duration_ms: Option<u32>,

    /// Idle timeout before triggering a response (in milliseconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_ms: Option<u32>,

    /// Whether to automatically create a response when speech ends
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_response: Option<bool>,

    /// Whether to interrupt the current response when user starts speaking
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interrupt_response: Option<bool>,
}

impl Default for TurnDetectionConfig {
    fn default() -> Self {
        Self {
            detection_type: TurnDetectionType::ServerVad,
            threshold: Some(0.5),
            prefix_padding_ms: Some(300),
            silence_duration_ms: Some(200),
            idle_timeout_ms: None,
            create_response: Some(true),
            interrupt_response: Some(true),
        }
    }
}

impl TurnDetectionConfig {
    /// Creates a new turn detection config with server VAD enabled.
    pub fn server_vad() -> Self {
        Self::default()
    }

    /// Creates a config for manual turn detection (no VAD).
    pub fn manual() -> Self {
        Self {
            detection_type: TurnDetectionType::None,
            threshold: None,
            prefix_padding_ms: None,
            silence_duration_ms: None,
            idle_timeout_ms: None,
            create_response: None,
            interrupt_response: None,
        }
    }

    /// Sets the VAD threshold (0.0 to 1.0).
    pub fn with_threshold(mut self, threshold: f32) -> Self {
        self.threshold = Some(threshold.clamp(0.0, 1.0));
        self
    }

    /// Sets the prefix padding in milliseconds.
    pub fn with_prefix_padding_ms(mut self, ms: u32) -> Self {
        self.prefix_padding_ms = Some(ms);
        self
    }

    /// Sets the silence duration in milliseconds.
    pub fn with_silence_duration_ms(mut self, ms: u32) -> Self {
        self.silence_duration_ms = Some(ms);
        self
    }

    /// Sets whether to automatically create responses.
    pub fn with_create_response(mut self, create: bool) -> Self {
        self.create_response = Some(create);
        self
    }

    /// Sets whether to interrupt responses when user speaks.
    pub fn with_interrupt_response(mut self, interrupt: bool) -> Self {
        self.interrupt_response = Some(interrupt);
        self
    }
}

/// Input audio configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioInputConfig {
    /// Audio format configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,

    /// Transcription configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transcription: Option<TranscriptionConfig>,

    /// Noise reduction configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub noise_reduction: Option<NoiseReductionConfig>,

    /// Turn detection configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_detection: Option<TurnDetectionConfig>,
}

impl AudioInputConfig {
    /// Creates a new input audio config with default PCM format.
    pub fn new() -> Self {
        Self {
            format: Some(AudioFormat::default()),
            transcription: None,
            noise_reduction: None,
            turn_detection: Some(TurnDetectionConfig::default()),
        }
    }

    /// Enables input transcription.
    pub fn with_transcription(mut self, model: Option<String>) -> Self {
        self.transcription = Some(TranscriptionConfig { model });
        self
    }

    /// Sets the turn detection configuration.
    pub fn with_turn_detection(mut self, config: TurnDetectionConfig) -> Self {
        self.turn_detection = Some(config);
        self
    }

    /// Disables turn detection (manual mode).
    pub fn without_turn_detection(mut self) -> Self {
        self.turn_detection = None;
        self
    }

    /// Enables noise reduction.
    pub fn with_noise_reduction(mut self, noise_reduction_type: &str) -> Self {
        self.noise_reduction = Some(NoiseReductionConfig {
            noise_reduction_type: noise_reduction_type.to_string(),
        });
        self
    }
}

/// Transcription configuration for input audio.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionConfig {
    /// The transcription model to use (e.g., "gpt-4o-transcribe")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// Noise reduction configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseReductionConfig {
    /// Type of noise reduction
    #[serde(rename = "type")]
    pub noise_reduction_type: String,
}

/// Output audio configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioOutputConfig {
    /// Audio format configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AudioFormat>,

    /// The voice to use for audio output
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<RealtimeVoice>,

    /// Speech speed multiplier (0.25 to 4.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
}

impl Default for AudioOutputConfig {
    fn default() -> Self {
        Self {
            format: Some(AudioFormat::default()),
            voice: Some(RealtimeVoice::Alloy),
            speed: Some(1.0),
        }
    }
}

impl AudioOutputConfig {
    /// Creates a new output audio config.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the voice for audio output.
    pub fn with_voice(mut self, voice: RealtimeVoice) -> Self {
        self.voice = Some(voice);
        self
    }

    /// Sets the speech speed (0.25 to 4.0).
    pub fn with_speed(mut self, speed: f32) -> Self {
        self.speed = Some(speed.clamp(0.25, 4.0));
        self
    }
}

/// Combined audio configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AudioConfig {
    /// Input audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<AudioInputConfig>,

    /// Output audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<AudioOutputConfig>,
}

/// Output modality options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputModality {
    /// Text output
    Text,
    /// Audio output
    Audio,
}

/// Tool choice configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolChoice {
    /// String value like "auto", "none", "required"
    String(String),
    /// Specific tool choice
    Specific {
        #[serde(rename = "type")]
        tool_type: String,
        name: String,
    },
}

impl Default for ToolChoice {
    fn default() -> Self {
        ToolChoice::String("auto".to_string())
    }
}

/// Tool definition for the realtime session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    /// Tool type (always "function" for now)
    #[serde(rename = "type")]
    pub tool_type: String,

    /// Function name
    pub name: String,

    /// Function description
    pub description: String,

    /// JSON Schema for the function parameters
    pub parameters: serde_json::Value,
}

impl Tool {
    /// Creates a new function tool.
    pub fn function(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
    ) -> Self {
        Self {
            tool_type: "function".to_string(),
            name: name.into(),
            description: description.into(),
            parameters,
        }
    }
}

/// Main configuration for a Realtime session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeConfig {
    /// Session type (must be "realtime" for speech-to-speech)
    #[serde(rename = "type")]
    pub session_type: String,

    /// The model to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<RealtimeModel>,

    /// Output modalities (text, audio, or both)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<OutputModality>>,

    /// System instructions for the model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    /// Audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioConfig>,

    /// Tools available to the model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,

    /// Tool choice configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,

    /// Maximum output tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<MaxOutputTokens>,

    /// Temperature for response generation (0.6 to 1.2)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
}

/// Max output tokens configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MaxOutputTokens {
    /// Specific number of tokens
    Count(u32),
    /// Infinite tokens
    Inf(String),
}

impl Default for MaxOutputTokens {
    fn default() -> Self {
        MaxOutputTokens::Inf("inf".to_string())
    }
}

impl Default for RealtimeConfig {
    fn default() -> Self {
        Self {
            session_type: "realtime".to_string(),
            model: Some(RealtimeModel::default()),
            output_modalities: Some(vec![OutputModality::Audio]),
            instructions: None,
            audio: Some(AudioConfig {
                input: Some(AudioInputConfig::new()),
                output: Some(AudioOutputConfig::default()),
            }),
            tools: None,
            tool_choice: Some(ToolChoice::default()),
            max_output_tokens: Some(MaxOutputTokens::default()),
            temperature: None,
        }
    }
}

impl RealtimeConfig {
    /// Creates a new realtime configuration with defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the model to use.
    pub fn with_model(mut self, model: RealtimeModel) -> Self {
        self.model = Some(model);
        self
    }

    /// Sets the voice for audio output.
    pub fn with_voice(mut self, voice: RealtimeVoice) -> Self {
        if let Some(ref mut audio) = self.audio {
            if let Some(ref mut output) = audio.output {
                output.voice = Some(voice);
            } else {
                audio.output = Some(AudioOutputConfig {
                    voice: Some(voice),
                    ..Default::default()
                });
            }
        } else {
            self.audio = Some(AudioConfig {
                input: Some(AudioInputConfig::new()),
                output: Some(AudioOutputConfig {
                    voice: Some(voice),
                    ..Default::default()
                }),
            });
        }
        self
    }

    /// Sets the system instructions.
    pub fn with_instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Sets the output modalities.
    pub fn with_output_modalities(mut self, modalities: Vec<OutputModality>) -> Self {
        self.output_modalities = Some(modalities);
        self
    }

    /// Enables text output in addition to audio.
    pub fn with_text_output(mut self) -> Self {
        self.output_modalities = Some(vec![OutputModality::Audio, OutputModality::Text]);
        self
    }

    /// Sets the turn detection configuration.
    pub fn with_turn_detection(mut self, config: TurnDetectionConfig) -> Self {
        if let Some(ref mut audio) = self.audio {
            if let Some(ref mut input) = audio.input {
                input.turn_detection = Some(config);
            }
        }
        self
    }

    /// Disables server VAD (manual mode).
    pub fn without_turn_detection(mut self) -> Self {
        if let Some(ref mut audio) = self.audio {
            if let Some(ref mut input) = audio.input {
                input.turn_detection = None;
            }
        }
        self
    }

    /// Enables input audio transcription with a specific model.
    pub fn with_input_transcription(mut self) -> Self {
        self.with_input_transcription_model("gpt-4o-transcribe")
    }

    /// Enables input audio transcription with a specific model.
    pub fn with_input_transcription_model(mut self, model: &str) -> Self {
        if let Some(ref mut audio) = self.audio {
            if let Some(ref mut input) = audio.input {
                input.transcription = Some(TranscriptionConfig {
                    model: Some(model.to_string()),
                });
            }
        }
        self
    }

    /// Sets the temperature for response generation.
    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature.clamp(0.6, 1.2));
        self
    }

    /// Sets the maximum output tokens.
    pub fn with_max_output_tokens(mut self, tokens: u32) -> Self {
        self.max_output_tokens = Some(MaxOutputTokens::Count(tokens));
        self
    }

    /// Sets the speech speed (0.25 to 4.0).
    pub fn with_speed(mut self, speed: f32) -> Self {
        if let Some(ref mut audio) = self.audio {
            if let Some(ref mut output) = audio.output {
                output.speed = Some(speed.clamp(0.25, 4.0));
            }
        }
        self
    }

    /// Adds a tool to the session.
    pub fn with_tool(mut self, tool: Tool) -> Self {
        if let Some(ref mut tools) = self.tools {
            tools.push(tool);
        } else {
            self.tools = Some(vec![tool]);
        }
        self
    }

    /// Sets the tool choice.
    pub fn with_tool_choice(mut self, choice: ToolChoice) -> Self {
        self.tool_choice = Some(choice);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = RealtimeConfig::default();
        assert_eq!(config.session_type, "realtime");
        assert!(config.model.is_some());
        assert!(config.audio.is_some());
    }

    #[test]
    fn test_config_builder() {
        let config = RealtimeConfig::new()
            .with_voice(RealtimeVoice::Coral)
            .with_instructions("Be helpful")
            .with_temperature(0.8);

        assert_eq!(config.instructions, Some("Be helpful".to_string()));
        assert_eq!(config.temperature, Some(0.8));

        let voice = config
            .audio
            .as_ref()
            .and_then(|a| a.output.as_ref())
            .and_then(|o| o.voice);
        assert_eq!(voice, Some(RealtimeVoice::Coral));
    }

    #[test]
    fn test_model_serialization() {
        let model = RealtimeModel::GptRealtime;
        let serialized = serde_json::to_string(&model).unwrap();
        assert_eq!(serialized, "\"gpt-realtime\"");
    }

    #[test]
    fn test_voice_serialization() {
        let voice = RealtimeVoice::Alloy;
        let serialized = serde_json::to_string(&voice).unwrap();
        assert_eq!(serialized, "\"alloy\"");
    }
}
