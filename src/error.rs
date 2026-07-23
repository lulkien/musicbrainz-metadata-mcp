use thiserror::Error;

#[derive(Error, Debug)]
pub enum McpError {
    #[error("API error: {0}")]
    Api(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

impl From<Box<dyn std::error::Error>> for McpError {
    fn from(e: Box<dyn std::error::Error>) -> Self {
        McpError::Api(e.to_string())
    }
}

impl From<musicbrainz_rs::ApiEndpointError> for McpError {
    fn from(e: musicbrainz_rs::ApiEndpointError) -> Self {
        if let Some(mb_err) = e.as_musicbrainz_error() {
            McpError::Api(format!("MusicBrainz error: {mb_err}"))
        } else {
            McpError::Api(e.to_string())
        }
    }
}
