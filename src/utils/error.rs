use axum::{Json, http::StatusCode, response::IntoResponse};
use jsonwebtoken::errors::ErrorKind;
use serde_json::json;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    AddrParser(std::net::AddrParseError),
    Argon2(argon2::Error),
    Base64(base64::DecodeError),
    Jwt(JwtError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AddrParser(error) => write!(f, "{error}"),
            Self::Argon2(error) => write!(f, "{error}"),
            Self::Base64(error) => write!(f, "{error}"),
            Self::Jwt(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::net::AddrParseError> for Error {
    fn from(err: std::net::AddrParseError) -> Self {
        Self::AddrParser(err)
    }
}

impl From<argon2::Error> for Error {
    fn from(err: argon2::Error) -> Self {
        Self::Argon2(err)
    }
}

impl From<base64::DecodeError> for Error {
    fn from(err: base64::DecodeError) -> Self {
        Self::Base64(err)
    }
}

impl From<jsonwebtoken::errors::Error> for Error {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        Self::Jwt(err.into())
    }
}

impl From<JwtError> for Error {
    fn from(err: JwtError) -> Self {
        Self::Jwt(err)
    }
}

#[derive(Debug)]
pub enum JwtError {
    Expired,
    Invalid,
    InvalidSignature,
    UnsupportedAlgorithm,
    InvalidClaim,
    TokenCreationFailed(String),
    TokenError(String),
}

impl std::fmt::Display for JwtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JwtError::Expired => write!(f, "Token has expired"),
            JwtError::Invalid => write!(f, "Token is invalid or malformed"),
            JwtError::InvalidSignature => write!(f, "Invalid signature"),
            JwtError::UnsupportedAlgorithm => write!(f, "Unsupported algorithm"),
            JwtError::InvalidClaim => write!(f, "Missing or invalid claim"),
            JwtError::TokenCreationFailed(msg) => write!(f, "Token creation failed: {}", msg),
            JwtError::TokenError(msg) => write!(f, "Unexpected JWT error: {}", msg),
        }
    }
}

impl std::error::Error for JwtError {}

impl From<jsonwebtoken::errors::Error> for JwtError {
    fn from(err: jsonwebtoken::errors::Error) -> Self {
        match err.kind() {
            ErrorKind::InvalidToken => JwtError::Invalid,
            ErrorKind::InvalidSignature => JwtError::InvalidSignature,
            ErrorKind::ExpiredSignature => JwtError::Expired,
            ErrorKind::InvalidAlgorithmName => JwtError::UnsupportedAlgorithm,
            ErrorKind::InvalidIssuer
            | ErrorKind::InvalidAudience
            | ErrorKind::InvalidSubject
            | ErrorKind::InvalidAlgorithm
            | ErrorKind::InvalidKeyFormat
            | ErrorKind::MissingRequiredClaim(_)
            | ErrorKind::InvalidRsaKey(_)
            | ErrorKind::InvalidEcdsaKey => JwtError::InvalidClaim,

            ErrorKind::Base64(_) | ErrorKind::Json(_) | ErrorKind::Utf8(_) => {
                JwtError::TokenCreationFailed(err.to_string())
            }

            _ => JwtError::TokenError(err.to_string()),
        }
    }
}

impl IntoResponse for JwtError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            JwtError::Expired => StatusCode::UNAUTHORIZED,
            JwtError::Invalid | JwtError::InvalidSignature => StatusCode::BAD_REQUEST,
            JwtError::UnsupportedAlgorithm => StatusCode::BAD_REQUEST,
            JwtError::InvalidClaim => StatusCode::BAD_REQUEST,
            JwtError::TokenCreationFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,
            JwtError::TokenError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let message = self.to_string();
        let body = Json(json!({ "error": message }));
        (status, body).into_response()
    }
}
