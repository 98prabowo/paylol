use axum::http::StatusCode;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Database(String),
    Redis(redis::RedisError),
    Repository(crate::repositories::Error),
    UserAlreadyExist,
    UserNotFound,
    InvalidCredentials,
    Util(crate::utils::Error),
    Query(sqlx::error::Error),
}

impl Error {
    pub fn client_message(&self) -> (StatusCode, String) {
        match self {
            Self::Database(_) | Self::Redis(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),
            Self::UserAlreadyExist => (StatusCode::BAD_REQUEST, "User already exist".to_string()),
            Self::UserNotFound => (StatusCode::NOT_FOUND, "User not found".to_string()),
            Self::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string())
            }
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Unexpected error occurred".to_string(),
            ),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(f, "{error}"),
            Self::Redis(error) => write!(f, "{error}"),
            Self::Repository(error) => write!(f, "{error}"),
            Self::UserAlreadyExist => write!(f, "user already exist"),
            Self::UserNotFound => write!(f, "user not found"),
            Self::InvalidCredentials => write!(f, "invalid credentials"),
            Self::Util(error) => write!(f, "{error}"),
            Self::Query(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<redis::RedisError> for Error {
    fn from(err: redis::RedisError) -> Self {
        Self::Redis(err)
    }
}

impl From<crate::repositories::Error> for Error {
    fn from(err: crate::repositories::Error) -> Self {
        Self::Repository(err)
    }
}

impl From<crate::utils::Error> for Error {
    fn from(err: crate::utils::Error) -> Self {
        Self::Util(err)
    }
}

impl From<sqlx::error::Error> for Error {
    fn from(err: sqlx::error::Error) -> Self {
        Self::Query(err)
    }
}
