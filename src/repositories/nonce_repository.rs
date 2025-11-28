use redis::AsyncCommands;

use crate::{repositories::Result, state::RedisPool, utils::AppConfig};

pub struct NonceRepository<'a> {
    config: &'a AppConfig,
    redis: &'a RedisPool,
}

impl<'a> NonceRepository<'a> {
    pub fn new(config: &'a AppConfig, redis: &'a RedisPool) -> Self {
        Self { config, redis }
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        let mut conn = self.redis.clone();
        let result = conn.get::<_, Option<String>>(&key).await?;
        Ok(result)
    }

    pub async fn set(&self, key: &str, value: &str) -> Result<()> {
        let mut conn = self.redis.clone();
        let ttl = self.config.nonce_durations;
        conn.set_ex::<_, _, ()>(key, value, ttl).await.map_err(Into::into)
    }
}
