use redis::AsyncCommands;

use crate::{services::Result, state::RedisPool, utils::{generate_nonce, AppConfig}};

const NONCE_PREFIX: &str = "nonce:";

pub struct NonceService<'a> {
    config: &'a AppConfig,
    redis: &'a RedisPool,
}

impl<'a> NonceService<'a> {
    pub fn new(config: &'a AppConfig, redis: &'a RedisPool) -> Self {
        Self { config, redis }
    }
    
    pub async fn create_nonce(&self, wallet_address: &str, ttl_seconds: u64) -> Result<String> {
        let key = self.get_key(wallet_address);
        let mut conn = self.redis.clone();

        if let Ok(Some(existing)) = conn.get::<_, Option<String>>(&key).await {
            tracing::debug!(
                key = %key,
                "Reusing existing nonce (still active)"
            );
            return Ok(existing);
        }

        let nonce = generate_nonce(self.config.nonce_length.into());
        conn.set_ex::<_, _, ()>(&key, &nonce, ttl_seconds).await?;

        tracing::info!(
            key = %key,
            ttl = ttl_seconds,
            "Generated new nonce and stored in Redis"
        );

        Ok(nonce)
    }

    pub async fn verify_nonce(&self, wallet_address: &str, provided_nonce: &str) -> Result<bool> {
        let key = self.get_key(wallet_address);
        let mut conn = self.redis.clone();

        let stored_nonce: Option<String> = conn.get(&key).await?;

        conn.del::<_, ()>(&key).await?;

        let is_verified = stored_nonce
            .map(|n| n == provided_nonce)
            .unwrap_or(false);

        Ok(is_verified)
    }

    fn get_key(&self, key: &str) -> String {
        format!("{NONCE_PREFIX}:{key}")
    }
}
