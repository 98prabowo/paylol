mod error;
mod login_services;
mod nonce_service;
mod registration_service;

pub use error::*;
pub use login_services::*;
pub use nonce_service::*;
pub use registration_service::*;

use sqlx::PgPool;

use crate::{state::RedisPool, utils::{AppConfig, HashManager, JwtManager}};

pub struct Services<'a> {
    pub login: LoginService<'a>,
    pub nonce: NonceService<'a>,
    pub registration: RegistrationService<'a>,
}

impl<'a> Services<'a> {
    pub fn new(
        pool: &'a PgPool,
        redis: &'a RedisPool,
        config: &'a AppConfig,
        hash_manager: &'a HashManager,
        jwt_manager: &'a JwtManager,
    ) -> Self {
        Self {
            registration: RegistrationService::new(pool, config, hash_manager, jwt_manager),
            nonce: NonceService::new(config, redis),
            login: LoginService::new(pool, config, hash_manager, jwt_manager),
        }
    }
}
