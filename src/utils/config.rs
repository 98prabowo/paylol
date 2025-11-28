use std::{env, net::SocketAddr};

use crate::utils::Result;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub ip_address: String,
    pub server_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_durations: i64,
    pub nonce_length: u16,
    pub nonce_durations: u64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            ip_address: env::var("IP_ADDRESS").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: env::var("SERVER_PORT")
                .ok()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(3000),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set at .env"),
            redis_url: env::var("REDIS_URL").expect("REDIS_URL must be set at .env"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set at .env"),
            jwt_issuer: env::var("JWT_ISSUER").expect("JWT_ISSUER must be set at .env"),
            jwt_durations: env::var("JWT_TTL")
                .ok()
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(3600),
            nonce_length: env::var("NONCE_LENGTH")
                .ok()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(16),
            nonce_durations: env::var("NONCE_TTL")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(300),
        }
    }

    pub fn socket_addr(&self) -> Result<SocketAddr> {
        let addr: SocketAddr = format!("{}:{}", self.ip_address, self.server_port).parse()?;
        Ok(addr)
    }
}
