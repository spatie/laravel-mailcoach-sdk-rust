//! Errors preserve HTTP failures separately from transport and decoding failures.

use std::collections::BTreeMap;

/// Failure from configuring a client or communicating with Mailcoach.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The client settings are invalid.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A resource identifier is blank or a dot segment.
    #[error("Mailcoach resource identifiers must not be blank or dot segments")]
    InvalidIdentifier,
    /// A custom endpoint or pagination link escapes the configured API base.
    #[error("Mailcoach links must stay within the configured API origin and path")]
    InvalidApiUrl,
    /// Connection, timeout, TLS, or response-body failure.
    #[error("Mailcoach transport failed: {0}")]
    Transport(#[from] reqwest::Error),
    /// Native HTTP connection, timeout, or request construction failure.
    #[cfg(feature = "laravel")]
    #[error("Mailcoach native transport failed: {0}")]
    LaravelTransport(#[source] laravel::http::client::Error),
    /// The server returned a non-success HTTP status.
    #[error(transparent)]
    Api(#[from] Box<ApiError>),
    /// A successful response did not match the expected JSON resource.
    #[error("invalid Mailcoach JSON response: {0}")]
    Decode(#[from] serde_json::Error),
}

/// Invalid Mailcoach client settings. Construction never contacts the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// An API token is required.
    #[error("the Mailcoach SDK needs a nonempty API token")]
    MissingToken,
    /// The API token cannot be sent in an HTTP header.
    #[error("the Mailcoach API token contains invalid header characters")]
    InvalidToken,
    /// An absolute HTTP(S) URL without credentials, query, or fragment is required.
    #[error(
        "the Mailcoach SDK needs an absolute HTTP(S) endpoint without credentials, query, or fragment"
    )]
    InvalidEndpoint,
    /// A timeout must be positive.
    #[error("the Mailcoach SDK timeout must be greater than zero")]
    InvalidTimeout,
}

/// Classification of an unsuccessful HTTP response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiErrorKind {
    /// HTTP 401.
    Unauthorized,
    /// HTTP 403.
    Forbidden,
    /// HTTP 404.
    NotFound,
    /// HTTP 422.
    Validation,
    /// HTTP 429.
    RateLimited,
    /// Other client error (HTTP 4xx).
    Rejected,
    /// HTTP 5xx.
    Server,
    /// Another non-success status, including a redirect that was not followed.
    UnexpectedStatus,
}

/// HTTP failure, retaining the server body even for non-JSON error pages.
///
/// Bodies and validation messages may contain personal data. Avoid logging this
/// value with `Debug` in production. `Display` reports only the HTTP status.
#[derive(Debug, thiserror::Error)]
#[error("Mailcoach API returned HTTP {status}")]
pub struct ApiError {
    /// HTTP status code.
    pub status: u16,
    /// Actionable error category.
    pub kind: ApiErrorKind,
    /// Server's JSON `message`, when available.
    pub message: Option<String>,
    /// Field validation errors from the JSON `errors` object.
    pub errors: BTreeMap<String, Vec<String>>,
    /// Exact `Retry-After` header, in seconds or HTTP-date form.
    pub retry_after: Option<String>,
    /// Original response bytes, including non-UTF-8 error bodies.
    pub body: Vec<u8>,
}

impl ApiError {
    pub(crate) fn from_response(status: u16, retry_after: Option<String>, body: Vec<u8>) -> Self {
        #[derive(serde::Deserialize, Default)]
        struct Details {
            message: Option<String>,
            #[serde(default)]
            errors: BTreeMap<String, Vec<String>>,
        }

        let details: Details = serde_json::from_slice(&body).unwrap_or_default();
        let kind = match status {
            401 => ApiErrorKind::Unauthorized,
            403 => ApiErrorKind::Forbidden,
            404 => ApiErrorKind::NotFound,
            422 => ApiErrorKind::Validation,
            429 => ApiErrorKind::RateLimited,
            400..=499 => ApiErrorKind::Rejected,
            500..=599 => ApiErrorKind::Server,
            _ => ApiErrorKind::UnexpectedStatus,
        };
        Self {
            status,
            kind,
            message: details.message,
            errors: details.errors,
            retry_after,
            body,
        }
    }
}
