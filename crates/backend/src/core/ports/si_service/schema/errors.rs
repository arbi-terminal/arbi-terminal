//! Typed errors returned by public SI operations.

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("SI has no valid JWT")]
    NotAuthenticated,

    #[error("SI returned an invalid response: {source}")]
    InvalidResponse { source: anyhow::Error },

    /// The SI service returned an HTTP 4xx response.
    #[error("SI HTTP service error ({status}): {source}")]
    HttpServiceError { status: u16, source: anyhow::Error },

    /// The SI service returned another non-successful HTTP response.
    #[error("SI HTTP internal service error ({status}): {source}")]
    HttpInternalServiceError { status: u16, source: anyhow::Error },

    #[error("SI internal error: {source}")]
    Internal {
        #[from]
        source: anyhow::Error,
    },
}
