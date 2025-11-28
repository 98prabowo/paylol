use sqlx::{PgPool, query_as};

use crate::{
    models::{IdentityProvider, UserIdentity},
    repositories::Result,
};

pub struct UserIdentityRepository<'a> {
    pool: &'a PgPool,
}

impl<'a> UserIdentityRepository<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &'a PgPool {
        self.pool
    }

    pub async fn create_identity(
        &self,
        user_id: i32,
        provider: IdentityProvider,
        provider_id: &str,
        verified: bool,
    ) -> Result<UserIdentity> {
        query_as!(
            UserIdentity,
            r#"
            INSERT INTO user_identities (user_id, provider, provider_id, verified)
            VALUES ($1, $2::TEXT, $3, $4)
            RETURNING id, user_id, provider as "provider: _", provider_id,
                      verified, metadata, created_at, updated_at,
                      deleted_at, restored_at
            "#,
            user_id,
            provider as IdentityProvider,
            provider_id,
            verified
        )
        .fetch_one(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_provider(
        &self,
        provider: IdentityProvider,
        provider_id: &str,
    ) -> Result<Option<UserIdentity>> {
        query_as!(
            UserIdentity,
            r#"
            SELECT id, user_id, provider as "provider: _", provider_id,
                   verified, metadata, created_at, updated_at,
                   deleted_at, restored_at
            FROM user_identities
            WHERE provider = $1::TEXT AND provider_id = $2 AND deleted_at IS NULL
            "#,
            provider as IdentityProvider,
            provider_id
        )
        .fetch_optional(self.pool)
        .await
        .map_err(Into::into)
    }
}
