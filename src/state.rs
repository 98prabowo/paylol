use redis::aio::ConnectionManager;
use sqlx::PgPool;

use crate::{
    services::Services,
    utils::{AppConfig, HashManager, JwtManager},
};

pub type RedisPool = ConnectionManager;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub pool: PgPool,
    pub redis: RedisPool,
    pub hash_manager: HashManager,
    pub jwt_manager: JwtManager,
}

impl AppState {
    pub fn services<'a>(&'a self) -> Services<'a> {
        Services::new(
            &self.pool,
            &self.redis,
            &self.config,
            &self.hash_manager,
            &self.jwt_manager,
        )
    }
}
