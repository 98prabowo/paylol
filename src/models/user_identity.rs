use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::prelude::{FromRow, Type};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Type)]
#[sqlx(type_name = "TEXT")]
#[serde(rename_all = "UPPERCASE")]
pub enum IdentityProvider {
    Email,
    Google,
    Apple,
}

impl Display for IdentityProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Email => "EMAIL",
                Self::Google => "GOOGLE",
                Self::Apple => "APPLE",
            }
        )
    }
}

impl From<&str> for IdentityProvider {
    fn from(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "GOOGLE" => Self::Google,
            "APPLE" => Self::Apple,
            _ => Self::Email,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserIdentity {
    pub id: i32,
    pub user_id: i32,
    pub provider: IdentityProvider,
    pub provider_id: String,
    pub verified: bool,
    pub metadata: Option<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub restored_at: Option<DateTime<Utc>>,
}
