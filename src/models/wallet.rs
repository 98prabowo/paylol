use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::{FromRow, Type};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Type)]
#[sqlx(type_name = "TEXT")]
#[serde(rename_all = "UPPERCASE")]
pub enum WalletBlockchain {
    Solana,
}

impl Display for WalletBlockchain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Solana => "SOLANA",
            }
        )
    }
}

impl From<&str> for WalletBlockchain {
    fn from(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "SOLANA" => Self::Solana,
            _ => Self::Solana,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "WALLET_CUSTODY", rename_all = "UPPERCASE")]
pub enum WalletCustody {
    Generated,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserWallet {
    pub id: i32,
    pub user_id: i32,
    pub address: String,
    pub blockchain: WalletBlockchain,
    pub custody: WalletCustody,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub restored_at: Option<DateTime<Utc>>,
}
