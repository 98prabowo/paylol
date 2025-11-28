use sqlx::PgPool;

use crate::{
    dtos::RegistrationResponse,
    repositories::{UserRepository, WalletRepository},
    services::{Error, Result},
    utils::{AppConfig, HashManager, JwtManager, JwtProvider},
};

pub struct RegistrationService<'a> {
    user_repo: UserRepository<'a>,
    wallet_repo: WalletRepository<'a>,
    config: &'a AppConfig,
    hash_manager: &'a HashManager,
    jwt_manager: &'a JwtManager,
}

impl<'a> RegistrationService<'a> {
    pub fn new(
        pool: &'a PgPool,
        config: &'a AppConfig,
        hash_manager: &'a HashManager,
        jwt_manager: &'a JwtManager,
    ) -> Self {
        Self {
            user_repo: UserRepository::new(pool),
            wallet_repo: WalletRepository::new(pool),
            config,
            hash_manager,
            jwt_manager,
        }
    }

    pub async fn register_user_with_wallet(
        &self,
        username: &str,
        email: Option<&str>,
        password: Option<&str>,
        wallet_address: &str,
    ) -> Result<RegistrationResponse> {
        if self
            .user_repo
            .exist_by_username_or_email(username, email)
            .await?
        {
            return Err(Error::UserAlreadyExist);
        }

        let password_hash = password.map(|p| self.hash_manager.hash(p)).transpose()?;

        let mut tx = self
            .user_repo
            .pool()
            .begin()
            .await
            .map_err(|e| Error::Database(format!("failed to begin registration tx: {e}")))?;

        let user = self
            .user_repo
            .create_user_tx(&mut tx, username, email, password_hash.as_deref())
            .await?;

        self.wallet_repo
            .create_wallet_tx(&mut tx, user.id, wallet_address, None, None)
            .await?;

        tx.commit()
            .await
            .map_err(|e| Error::Database(format!("failed to commit registration tx: {e}")))?;

        let token = self.jwt_manager.sign(user.id, self.config.jwt_durations)?;
        let response = RegistrationResponse::new_bearer_token(token, user);

        Ok(response)
    }
}
