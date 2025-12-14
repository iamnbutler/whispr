//! Error types for the Whispr crate.

use thiserror::Error;

/// The main error type for this crate.
#[derive(Error, Debug)]
pub enum Error {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON serialization/deserialization failed
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// OpenAI API returned an error
    #[error("OpenAI API error: {message}")]
    Api {
        /// The error message from the API
        message: String,
        /// The error type, if provided
        error_type: Option<String>,
        /// The error code, if provided
        code: Option<String>,
    },

    /// Invalid input provided
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// IO error (file operations, etc.)
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Missing required field
    #[error("Missing required field: {0}")]
    MissingField(&'static str),

    /// Audio format error
    #[error("Audio format error: {0}")]
    AudioFormat(String),
}

/// OpenAI API error response structure
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ApiErrorResponse {
    pub error: ApiError,
}

/// Inner error structure from OpenAI API
#[derive(Debug, serde::Deserialize)]
pub(crate) struct ApiError {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: Option<String>,
    pub code: Option<String>,
}

impl From<ApiErrorResponse> for Error {
    fn from(response: ApiErrorResponse) -> Self {
        Error::Api {
            message: response.error.message,
            error_type: response.error.error_type,
            code: response.error.code,
        }
    }
}
