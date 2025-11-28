use crate::{repositories, services, utils};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Db(DbError),
    Redis(redis::RedisError),
    Io(std::io::Error),
    Repositories(repositories::Error),
    Services(services::Error),
    Utils(utils::Error),
    Custom(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Db(error) => write!(f, "{error}"),
            Self::Redis(error) => write!(f, "{error}"),
            Self::Io(error) => write!(f, "{error}"),
            Self::Repositories(error) => write!(f, "{error}"),
            Self::Services(error) => write!(f, "{error}"),
            Self::Utils(error) => write!(f, "{error}"),
            Self::Custom(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err.into())
    }
}

impl From<sqlx::migrate::MigrateError> for Error {
    fn from(err: sqlx::migrate::MigrateError) -> Self {
        Self::Db(err.into())
    }
}

impl From<DbError> for Error {
    fn from(err: DbError) -> Self {
        Self::Db(err)
    }
}

impl From<redis::RedisError> for Error {
    fn from(err: redis::RedisError) -> Self {
        Self::Redis(err)
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<repositories::Error> for Error {
    fn from(err: repositories::Error) -> Self {
        Self::Repositories(err)
    }
}

impl From<services::Error> for Error {
    fn from(err: services::Error) -> Self {
        Self::Services(err)
    }
}

impl From<utils::Error> for Error {
    fn from(err: utils::Error) -> Self {
        Self::Utils(err)
    }
}

#[derive(Debug)]
pub enum DbError {
    Connection(sqlx::Error),
    Migration(sqlx::migrate::MigrateError),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connection(error) => write!(f, "{error}"),
            Self::Migration(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<sqlx::Error> for DbError {
    fn from(err: sqlx::Error) -> Self {
        Self::Connection(err)
    }
}

impl From<sqlx::migrate::MigrateError> for DbError {
    fn from(err: sqlx::migrate::MigrateError) -> Self {
        Self::Migration(err)
    }
}
