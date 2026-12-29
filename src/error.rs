use std::fmt;

/// Errors returned by [`crate::Gravity`].
#[derive(Debug)]
pub enum Error {
    /// The publisher API key is missing or blank.
    MissingApiKey,
    /// The HTTP client could not be built.
    Http(reqwest::Error),
    /// The Gravity API returned a non-success status other than no-fill.
    Status {
        /// HTTP status code.
        status: u16,
        /// Response body, if it could be read.
        body: String,
    },
    /// The response body was not a recognized ad payload.
    Decode(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingApiKey => write!(
                f,
                "Gravity API key is missing; set GRAVITY_API_KEY or pass a key to Gravity::new"
            ),
            Self::Http(err) => write!(f, "{err}"),
            Self::Status { status, body } => {
                if body.is_empty() {
                    write!(f, "Gravity API returned HTTP {status}")
                } else {
                    write!(f, "Gravity API returned HTTP {status}: {body}")
                }
            }
            Self::Decode(msg) => write!(f, "failed to decode Gravity ad response: {msg}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(err) => Some(err),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Self::Http(err)
    }
}
