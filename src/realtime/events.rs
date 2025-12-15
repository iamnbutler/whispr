//! Client and server event types for the Realtime API.
//!
//! This module defines all the event types used in WebSocket communication
//! with the OpenAI Realtime API.

use serde::{Deserialize, Serialize};

use super::config::{AudioConfig, Tool, ToolChoice};

// =============================================================================
// Common Types
// =============================================================================

/// Error information from the Realtime API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeError {
    /// The error type
    #[serde(rename = "type")]
    pub error_type: String,

    /// Error code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,

    /// Human-readable error message
    pub message: String,

    /// Parameter that caused the error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,

    /// Event ID that caused the error
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
}

/// Token usage information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    /// Total tokens used
    pub total_tokens: u32,

    /// Input tokens used
    pub input_tokens: u32,

    /// Output tokens used
    pub output_tokens: u32,

    /// Input token details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_token_details: Option<InputTokenDetails>,

    /// Output token details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_token_details: Option<OutputTokenDetails>,
}

/// Details about input token usage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputTokenDetails {
    /// Text tokens
    #[serde(default)]
    pub text_tokens: u32,

    /// Audio tokens
    #[serde(default)]
    pub audio_tokens: u32,

    /// Image tokens
    #[serde(default)]
    pub image_tokens: u32,

    /// Cached tokens
    #[serde(default)]
    pub cached_tokens: u32,

    /// Cached token details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens_details: Option<CachedTokenDetails>,
}

/// Details about cached tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedTokenDetails {
    /// Text tokens
    #[serde(default)]
    pub text_tokens: u32,

    /// Audio tokens
    #[serde(default)]
    pub audio_tokens: u32,

    /// Image tokens
    #[serde(default)]
    pub image_tokens: u32,
}

/// Details about output token usage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputTokenDetails {
    /// Text tokens
    #[serde(default)]
    pub text_tokens: u32,

    /// Audio tokens
    #[serde(default)]
    pub audio_tokens: u32,
}

/// Rate limit information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitInfo {
    /// Rate limit name (e.g., "requests", "tokens")
    pub name: String,

    /// Maximum limit
    pub limit: u32,

    /// Remaining quota
    pub remaining: u32,

    /// Seconds until reset
    pub reset_seconds: f64,
}

// =============================================================================
// Session Types
// =============================================================================

/// Realtime session configuration returned by the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeSession {
    /// Session type
    #[serde(rename = "type")]
    pub session_type: String,

    /// Object type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// Session ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// Model being used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,

    /// Output modalities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<String>>,

    /// System instructions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    /// Available tools
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,

    /// Tool choice
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,

    /// Maximum output tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<serde_json::Value>,

    /// Audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioConfig>,

    /// Session expiration time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
}

// =============================================================================
// Conversation Item Types
// =============================================================================

/// Role of a conversation item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConversationItemRole {
    /// User message
    User,
    /// Assistant message
    Assistant,
    /// System message
    System,
}

/// Type of conversation item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationItemType {
    /// Message item
    Message,
    /// Function call item
    FunctionCall,
    /// Function call output item
    FunctionCallOutput,
}

/// Status of a conversation item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationItemStatus {
    /// Item is being processed
    InProgress,
    /// Item is complete
    Completed,
    /// Item processing failed
    Failed,
    /// Item was interrupted
    Interrupted,
    /// Item is incomplete
    Incomplete,
}

/// Content part of a conversation item.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    /// Input text content
    InputText { text: String },
    /// Input audio content
    InputAudio {
        #[serde(skip_serializing_if = "Option::is_none")]
        audio: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        transcript: Option<String>,
    },
    /// Output text content
    OutputText { text: String },
    /// Output audio content
    OutputAudio {
        #[serde(skip_serializing_if = "Option::is_none")]
        audio: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        transcript: Option<String>,
    },
    /// Text content (generic)
    Text { text: String },
    /// Audio content (generic)
    Audio {
        #[serde(skip_serializing_if = "Option::is_none")]
        audio: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        transcript: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        format: Option<String>,
    },
}

impl ContentPart {
    /// Creates a new input text content part.
    pub fn input_text(text: impl Into<String>) -> Self {
        ContentPart::InputText { text: text.into() }
    }

    /// Creates a new input audio content part.
    pub fn input_audio(audio: Option<String>, transcript: Option<String>) -> Self {
        ContentPart::InputAudio { audio, transcript }
    }

    /// Gets the text content if available.
    pub fn text(&self) -> Option<&str> {
        match self {
            ContentPart::InputText { text } => Some(text),
            ContentPart::OutputText { text } => Some(text),
            ContentPart::Text { text } => Some(text),
            _ => None,
        }
    }

    /// Gets the transcript if available.
    pub fn transcript(&self) -> Option<&str> {
        match self {
            ContentPart::InputAudio { transcript, .. } => transcript.as_deref(),
            ContentPart::OutputAudio { transcript, .. } => transcript.as_deref(),
            ContentPart::Audio { transcript, .. } => transcript.as_deref(),
            _ => None,
        }
    }
}

/// Content for a conversation item - can be a list of parts or a string.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConversationItemContent {
    /// List of content parts
    Parts(Vec<ContentPart>),
    /// Simple text content
    Text(String),
}

impl ConversationItemContent {
    /// Gets all text from the content.
    pub fn text(&self) -> String {
        match self {
            ConversationItemContent::Parts(parts) => parts
                .iter()
                .filter_map(|p| p.text().or_else(|| p.transcript()))
                .collect::<Vec<_>>()
                .join(""),
            ConversationItemContent::Text(text) => text.clone(),
        }
    }
}

/// A conversation item in the Realtime API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationItem {
    /// Item ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// Object type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// Item type
    #[serde(rename = "type")]
    pub item_type: ConversationItemType,

    /// Item status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ConversationItemStatus>,

    /// Role (for message items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<ConversationItemRole>,

    /// Content (for message items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<ContentPart>>,

    /// Function call ID (for function_call and function_call_output items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_id: Option<String>,

    /// Function name (for function_call items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// Function arguments (for function_call items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,

    /// Function output (for function_call_output items)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

impl ConversationItem {
    /// Creates a new user message item with text content.
    pub fn user_text(text: impl Into<String>) -> Self {
        Self {
            id: None,
            object: None,
            item_type: ConversationItemType::Message,
            status: None,
            role: Some(ConversationItemRole::User),
            content: Some(vec![ContentPart::input_text(text)]),
            call_id: None,
            name: None,
            arguments: None,
            output: None,
        }
    }

    /// Creates a new user message item with audio content.
    pub fn user_audio(audio: String) -> Self {
        Self {
            id: None,
            object: None,
            item_type: ConversationItemType::Message,
            status: None,
            role: Some(ConversationItemRole::User),
            content: Some(vec![ContentPart::input_audio(Some(audio), None)]),
            call_id: None,
            name: None,
            arguments: None,
            output: None,
        }
    }

    /// Creates a function call output item.
    pub fn function_output(call_id: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            id: None,
            object: None,
            item_type: ConversationItemType::FunctionCallOutput,
            status: None,
            role: None,
            content: None,
            call_id: Some(call_id.into()),
            name: None,
            arguments: None,
            output: Some(output.into()),
        }
    }

    /// Gets the text content of this item.
    pub fn text(&self) -> Option<String> {
        self.content.as_ref().map(|parts| {
            parts
                .iter()
                .filter_map(|p| p.text().or_else(|| p.transcript()))
                .collect::<Vec<_>>()
                .join("")
        })
    }
}

// =============================================================================
// Response Types
// =============================================================================

/// Response status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    /// Response is in progress
    InProgress,
    /// Response completed successfully
    Completed,
    /// Response was cancelled
    Cancelled,
    /// Response failed
    Failed,
    /// Response is incomplete
    Incomplete,
}

/// A response from the Realtime API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    /// Object type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,

    /// Response ID
    pub id: String,

    /// Response status
    pub status: ResponseStatus,

    /// Status details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_details: Option<serde_json::Value>,

    /// Output items
    #[serde(default)]
    pub output: Vec<ConversationItem>,

    /// Conversation ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,

    /// Output modalities
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<String>>,

    /// Maximum output tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<serde_json::Value>,

    /// Audio configuration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<serde_json::Value>,

    /// Usage information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,

    /// Metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

// =============================================================================
// Client Events
// =============================================================================

/// Response creation configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResponseConfig {
    /// System instructions override
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    /// Tools override
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,

    /// Output modalities override
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<String>>,

    /// Conversation mode ("auto" or "none")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,

    /// Input items for out-of-band responses
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<serde_json::Value>>,

    /// Metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

/// Events sent from the client to the server.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientEvent {
    /// Update session configuration
    #[serde(rename = "session.update")]
    SessionUpdate {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        session: serde_json::Value,
    },

    /// Append audio to the input buffer
    #[serde(rename = "input_audio_buffer.append")]
    InputAudioBufferAppend {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        /// Base64-encoded audio data
        audio: String,
    },

    /// Commit the input audio buffer
    #[serde(rename = "input_audio_buffer.commit")]
    InputAudioBufferCommit {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
    },

    /// Clear the input audio buffer
    #[serde(rename = "input_audio_buffer.clear")]
    InputAudioBufferClear {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
    },

    /// Create a new conversation item
    #[serde(rename = "conversation.item.create")]
    ConversationItemCreate {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        item: ConversationItem,
        #[serde(skip_serializing_if = "Option::is_none")]
        previous_item_id: Option<String>,
    },

    /// Retrieve a conversation item
    #[serde(rename = "conversation.item.retrieve")]
    ConversationItemRetrieve {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        item_id: String,
    },

    /// Truncate assistant audio
    #[serde(rename = "conversation.item.truncate")]
    ConversationItemTruncate {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        item_id: String,
        content_index: u32,
        audio_end_ms: u32,
    },

    /// Delete a conversation item
    #[serde(rename = "conversation.item.delete")]
    ConversationItemDelete {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        item_id: String,
    },

    /// Create a response
    #[serde(rename = "response.create")]
    ResponseCreate {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        response: Option<ResponseConfig>,
    },

    /// Cancel the current response
    #[serde(rename = "response.cancel")]
    ResponseCancel {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        response_id: Option<String>,
    },

    /// Clear the output audio buffer (WebRTC/SIP only)
    #[serde(rename = "output_audio_buffer.clear")]
    OutputAudioBufferClear {
        #[serde(skip_serializing_if = "Option::is_none")]
        event_id: Option<String>,
    },
}

impl ClientEvent {
    /// Creates a session update event.
    pub fn session_update(session: impl Serialize) -> Self {
        ClientEvent::SessionUpdate {
            event_id: None,
            session: serde_json::to_value(session).unwrap_or_default(),
        }
    }

    /// Creates an audio append event.
    pub fn audio_append(audio_base64: impl Into<String>) -> Self {
        ClientEvent::InputAudioBufferAppend {
            event_id: None,
            audio: audio_base64.into(),
        }
    }

    /// Creates an audio commit event.
    pub fn audio_commit() -> Self {
        ClientEvent::InputAudioBufferCommit { event_id: None }
    }

    /// Creates an audio clear event.
    pub fn audio_clear() -> Self {
        ClientEvent::InputAudioBufferClear { event_id: None }
    }

    /// Creates a conversation item create event.
    pub fn create_item(item: ConversationItem) -> Self {
        ClientEvent::ConversationItemCreate {
            event_id: None,
            item,
            previous_item_id: None,
        }
    }

    /// Creates a response create event.
    pub fn create_response() -> Self {
        ClientEvent::ResponseCreate {
            event_id: None,
            response: None,
        }
    }

    /// Creates a response create event with configuration.
    pub fn create_response_with_config(config: ResponseConfig) -> Self {
        ClientEvent::ResponseCreate {
            event_id: None,
            response: Some(config),
        }
    }

    /// Creates a response cancel event.
    pub fn cancel_response() -> Self {
        ClientEvent::ResponseCancel {
            event_id: None,
            response_id: None,
        }
    }
}

// =============================================================================
// Server Events
// =============================================================================

/// Input audio buffer committed event data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputAudioBufferCommittedEvent {
    /// The item ID of the created user message
    pub item_id: String,
    /// The previous item ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_item_id: Option<String>,
}

/// Speech started event data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputAudioBufferSpeechStartedEvent {
    /// Milliseconds from the start of audio when speech was detected
    pub audio_start_ms: u32,
    /// The item ID that will be created
    pub item_id: String,
}

/// Speech stopped event data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputAudioBufferSpeechStoppedEvent {
    /// Milliseconds from the start of audio when speech stopped
    pub audio_end_ms: u32,
    /// The item ID that will be created
    pub item_id: String,
}

/// Response done event data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseDoneEvent {
    /// The completed response
    pub response: Response,
}

/// Events received from the server.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    /// Error event
    Error {
        event_id: String,
        error: RealtimeError,
    },

    /// Session created
    #[serde(rename = "session.created")]
    SessionCreated {
        event_id: String,
        session: RealtimeSession,
    },

    /// Session updated
    #[serde(rename = "session.updated")]
    SessionUpdated {
        event_id: String,
        session: RealtimeSession,
    },

    /// Conversation item added
    #[serde(rename = "conversation.item.added")]
    ConversationItemAdded {
        event_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        previous_item_id: Option<String>,
        item: ConversationItem,
    },

    /// Conversation item done
    #[serde(rename = "conversation.item.done")]
    ConversationItemDone {
        event_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        previous_item_id: Option<String>,
        item: ConversationItem,
    },

    /// Conversation item retrieved
    #[serde(rename = "conversation.item.retrieved")]
    ConversationItemRetrieved {
        event_id: String,
        item: ConversationItem,
    },

    /// Input audio transcription completed
    #[serde(rename = "conversation.item.input_audio_transcription.completed")]
    InputAudioTranscriptionCompleted {
        event_id: String,
        item_id: String,
        content_index: u32,
        transcript: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        usage: Option<Usage>,
    },

    /// Input audio transcription delta
    #[serde(rename = "conversation.item.input_audio_transcription.delta")]
    InputAudioTranscriptionDelta {
        event_id: String,
        item_id: String,
        content_index: u32,
        delta: String,
    },

    /// Input audio transcription failed
    #[serde(rename = "conversation.item.input_audio_transcription.failed")]
    InputAudioTranscriptionFailed {
        event_id: String,
        item_id: String,
        content_index: u32,
        error: RealtimeError,
    },

    /// Conversation item truncated
    #[serde(rename = "conversation.item.truncated")]
    ConversationItemTruncated {
        event_id: String,
        item_id: String,
        content_index: u32,
        audio_end_ms: u32,
    },

    /// Conversation item deleted
    #[serde(rename = "conversation.item.deleted")]
    ConversationItemDeleted { event_id: String, item_id: String },

    /// Input audio buffer committed
    #[serde(rename = "input_audio_buffer.committed")]
    InputAudioBufferCommitted {
        event_id: String,
        item_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        previous_item_id: Option<String>,
    },

    /// Input audio buffer cleared
    #[serde(rename = "input_audio_buffer.cleared")]
    InputAudioBufferCleared { event_id: String },

    /// Speech started in input audio buffer
    #[serde(rename = "input_audio_buffer.speech_started")]
    InputAudioBufferSpeechStarted {
        event_id: String,
        audio_start_ms: u32,
        item_id: String,
    },

    /// Speech stopped in input audio buffer
    #[serde(rename = "input_audio_buffer.speech_stopped")]
    InputAudioBufferSpeechStopped {
        event_id: String,
        audio_end_ms: u32,
        item_id: String,
    },

    /// Input audio buffer timeout triggered
    #[serde(rename = "input_audio_buffer.timeout_triggered")]
    InputAudioBufferTimeoutTriggered {
        event_id: String,
        audio_start_ms: u32,
        audio_end_ms: u32,
        item_id: String,
    },

    /// Response created
    #[serde(rename = "response.created")]
    ResponseCreated {
        event_id: String,
        response: Response,
    },

    /// Response done
    #[serde(rename = "response.done")]
    ResponseDone {
        event_id: String,
        response: Response,
    },

    /// Response output item added
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded {
        event_id: String,
        response_id: String,
        output_index: u32,
        item: ConversationItem,
    },

    /// Response output item done
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone {
        event_id: String,
        response_id: String,
        output_index: u32,
        item: ConversationItem,
    },

    /// Response content part added
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        part: ContentPart,
    },

    /// Response content part done
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        part: ContentPart,
    },

    /// Output text delta
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        delta: String,
    },

    /// Output text done
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        text: String,
    },

    /// Output audio transcript delta
    #[serde(rename = "response.output_audio_transcript.delta")]
    ResponseOutputAudioTranscriptDelta {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        delta: String,
    },

    /// Output audio transcript done
    #[serde(rename = "response.output_audio_transcript.done")]
    ResponseOutputAudioTranscriptDone {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        transcript: String,
    },

    /// Output audio delta
    #[serde(rename = "response.output_audio.delta")]
    ResponseOutputAudioDelta {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
        /// Base64-encoded audio data
        delta: String,
    },

    /// Output audio done
    #[serde(rename = "response.output_audio.done")]
    ResponseOutputAudioDone {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        content_index: u32,
    },

    /// Function call arguments delta
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        call_id: String,
        delta: String,
    },

    /// Function call arguments done
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone {
        event_id: String,
        response_id: String,
        item_id: String,
        output_index: u32,
        call_id: String,
        arguments: String,
    },

    /// Rate limits updated
    #[serde(rename = "rate_limits.updated")]
    RateLimitsUpdated {
        event_id: String,
        rate_limits: Vec<RateLimitInfo>,
    },

    /// Unknown event (catch-all for forward compatibility)
    #[serde(other)]
    Unknown,
}

impl ServerEvent {
    /// Returns the event ID if available.
    pub fn event_id(&self) -> Option<&str> {
        match self {
            ServerEvent::Error { event_id, .. } => Some(event_id),
            ServerEvent::SessionCreated { event_id, .. } => Some(event_id),
            ServerEvent::SessionUpdated { event_id, .. } => Some(event_id),
            ServerEvent::ConversationItemAdded { event_id, .. } => Some(event_id),
            ServerEvent::ConversationItemDone { event_id, .. } => Some(event_id),
            ServerEvent::ConversationItemRetrieved { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioTranscriptionCompleted { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioTranscriptionDelta { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioTranscriptionFailed { event_id, .. } => Some(event_id),
            ServerEvent::ConversationItemTruncated { event_id, .. } => Some(event_id),
            ServerEvent::ConversationItemDeleted { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioBufferCommitted { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioBufferCleared { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioBufferSpeechStarted { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioBufferSpeechStopped { event_id, .. } => Some(event_id),
            ServerEvent::InputAudioBufferTimeoutTriggered { event_id, .. } => Some(event_id),
            ServerEvent::ResponseCreated { event_id, .. } => Some(event_id),
            ServerEvent::ResponseDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputItemAdded { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputItemDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseContentPartAdded { event_id, .. } => Some(event_id),
            ServerEvent::ResponseContentPartDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputTextDelta { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputTextDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputAudioTranscriptDelta { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputAudioTranscriptDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputAudioDelta { event_id, .. } => Some(event_id),
            ServerEvent::ResponseOutputAudioDone { event_id, .. } => Some(event_id),
            ServerEvent::ResponseFunctionCallArgumentsDelta { event_id, .. } => Some(event_id),
            ServerEvent::ResponseFunctionCallArgumentsDone { event_id, .. } => Some(event_id),
            ServerEvent::RateLimitsUpdated { event_id, .. } => Some(event_id),
            ServerEvent::Unknown => None,
        }
    }

    /// Returns true if this is an error event.
    pub fn is_error(&self) -> bool {
        matches!(self, ServerEvent::Error { .. })
    }

    /// Returns true if this is an audio delta event.
    pub fn is_audio_delta(&self) -> bool {
        matches!(self, ServerEvent::ResponseOutputAudioDelta { .. })
    }

    /// Returns true if this is a transcript delta event.
    pub fn is_transcript_delta(&self) -> bool {
        matches!(
            self,
            ServerEvent::ResponseOutputAudioTranscriptDelta { .. }
                | ServerEvent::ResponseOutputTextDelta { .. }
        )
    }

    /// Extracts the audio delta if this is an audio delta event.
    pub fn audio_delta(&self) -> Option<&str> {
        match self {
            ServerEvent::ResponseOutputAudioDelta { delta, .. } => Some(delta),
            _ => None,
        }
    }

    /// Extracts the transcript delta if this is a transcript event.
    pub fn transcript_delta(&self) -> Option<&str> {
        match self {
            ServerEvent::ResponseOutputAudioTranscriptDelta { delta, .. } => Some(delta),
            ServerEvent::ResponseOutputTextDelta { delta, .. } => Some(delta),
            ServerEvent::InputAudioTranscriptionDelta { delta, .. } => Some(delta),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_event_serialization() {
        let event = ClientEvent::audio_append("dGVzdA==");
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("input_audio_buffer.append"));
        assert!(json.contains("dGVzdA=="));
    }

    #[test]
    fn test_server_event_deserialization() {
        let json = r#"{
            "type": "session.created",
            "event_id": "event_123",
            "session": {
                "type": "realtime",
                "id": "sess_123",
                "model": "gpt-realtime"
            }
        }"#;

        let event: ServerEvent = serde_json::from_str(json).unwrap();
        match event {
            ServerEvent::SessionCreated { event_id, session } => {
                assert_eq!(event_id, "event_123");
                assert_eq!(session.session_type, "realtime");
            }
            _ => panic!("Expected SessionCreated event"),
        }
    }

    #[test]
    fn test_conversation_item_user_text() {
        let item = ConversationItem::user_text("Hello!");
        assert_eq!(item.item_type, ConversationItemType::Message);
        assert_eq!(item.role, Some(ConversationItemRole::User));
        assert_eq!(item.text(), Some("Hello!".to_string()));
    }

    #[test]
    fn test_unknown_event() {
        let json = r#"{"type": "some.future.event", "data": "test"}"#;
        let event: ServerEvent = serde_json::from_str(json).unwrap();
        assert!(matches!(event, ServerEvent::Unknown));
    }
}
