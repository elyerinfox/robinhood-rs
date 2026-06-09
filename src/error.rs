//! Error types for the crate.

use thiserror::Error;

/// The crate-wide result alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur while talking to the Robinhood API.
#[derive(Debug, Error)]
pub enum Error {
    /// The underlying HTTP transport failed (connection, timeout, TLS, ...).
    #[error("http transport error: {0}")]
    Http(#[from] reqwest::Error),

    /// A response body could not be (de)serialized into the expected type.
    #[error("json (de)serialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// A method that requires authentication was called before [`crate::Client::login`].
    #[error("`{0}` can only be called when logged in")]
    NotLoggedIn(&'static str),

    /// Login / MFA / device-approval failed.
    #[error("authentication failed: {0}")]
    Auth(String),

    /// The API returned a non-success status code.
    #[error("robinhood api returned status {status}: {body}")]
    Api {
        /// The HTTP status code.
        status: u16,
        /// The (possibly truncated) response body.
        body: String,
    },

    /// A function argument was invalid (e.g. a bad `interval`/`span`/`bounds`).
    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    /// A symbol, id, market, watchlist, etc. could not be resolved.
    #[error("not found: {0}")]
    NotFound(String),

    /// Reading/writing the persisted session file failed.
    #[error("session persistence error: {0}")]
    Session(String),

    /// A local I/O operation failed (token store, document download, csv export).
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl Error {
    pub(crate) fn invalid(msg: impl Into<String>) -> Self {
        Error::InvalidArgument(msg.into())
    }

    pub(crate) fn not_found(msg: impl Into<String>) -> Self {
        Error::NotFound(msg.into())
    }
}
