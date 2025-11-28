use sqlx::PgPool;

use crate::{
    dtos::LoginResponse,
    repositories::UserRepository,
    services::{Error, Result},
    utils::{AppConfig, HashManager, JwtManager, JwtProvider},
};

pub struct LoginService<'a> {
    user_repo: UserRepository<'a>,
    config: &'a AppConfig,
    hash_manager: &'a HashManager,
    jwt_manager: &'a JwtManager,
}

impl<'a> LoginService<'a> {
    pub fn new(
        pool: &'a PgPool,
        config: &'a AppConfig,
        hash_manager: &'a HashManager,
        jwt_manager: &'a JwtManager,
    ) -> Self {
        Self {
            user_repo: UserRepository::new(pool),
            config,
            hash_manager,
            jwt_manager,
        }
    }

    pub async fn login(&self, username_or_email: &str, password: &str) -> Result<LoginResponse> {
        let user = self
            .user_repo
            .find_by_username_or_email(username_or_email)
            .await?
            .ok_or(Error::UserNotFound)?;

        let Some(stored_hash) = user.password_hash.as_ref() else {
            return Err(Error::InvalidCredentials);
        };

        let verified = self.hash_manager.verify(password, stored_hash)?;
        if !verified {
            return Err(Error::InvalidCredentials);
        }

        let token = self.jwt_manager.sign(user.id, self.config.jwt_durations)?;
        let response = LoginResponse::new_bearer_token(token, user);

        Ok(response)
    }
}
