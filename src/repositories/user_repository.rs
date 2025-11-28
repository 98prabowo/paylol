use chrono::Utc;
use sqlx::{PgPool, Postgres, Transaction, query, query_as, query_scalar};

use crate::{models::User, repositories::Result};

pub struct UserRepository<'a> {
    pool: &'a PgPool,
}

impl<'a> UserRepository<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &'a PgPool {
        self.pool
    }

    pub async fn create_user(
        &self,
        username: &str,
        email: Option<&str>,
        password_hash: Option<&str>,
    ) -> Result<User> {
        query_as!(
            User,
            r#"
            INSERT INTO users (username, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING id, username, email, password_hash, created_at,
                      updated_at, deleted_at, restored_at, last_login_at
            "#,
            username,
            email,
            password_hash
        )
        .fetch_one(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn create_user_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        username: &str,
        email: Option<&str>,
        password_hash: Option<&str>,
    ) -> Result<User> {
        query_as!(
            User,
            r#"
            INSERT INTO users (username, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
            username,
            email,
            password_hash
        )
        .fetch_one(&mut **tx)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_id(&self, user_id: i32) -> Result<Option<User>> {
        query_as!(
            User,
            r#"
            SELECT * FROM users
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            user_id
        )
        .fetch_optional(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_username(&self, username: &str) -> Result<Option<User>> {
        query_as!(
            User,
            r#"
            SELECT * FROM users
            WHERE username = $1 AND deleted_at IS NULL
            "#,
            username
        )
        .fetch_optional(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<User>> {
        query_as!(
            User,
            r#"
            SELECT * FROM users
            WHERE email = $1 AND deleted_at IS NULL
            "#,
            email
        )
        .fetch_optional(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn find_by_username_or_email(&self, username_or_email: &str) -> Result<Option<User>> {
        query_as!(
            User,
            r#"
            SELECT * FROM users
            WHERE username = $1 OR email = $1
            LIMIT 1
            "#,
            username_or_email
        )
        .fetch_optional(self.pool)
        .await
        .map_err(Into::into)
    }

    pub async fn exist_by_username_or_email(
        &self,
        username: &str,
        email: Option<&str>,
    ) -> Result<bool> {
        let exists = query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM users
                WHERE (username = $1 OR ($2::TEXT IS NOT NULL AND email = $2))
                AND deleted_at IS NULL
            )
            "#,
            username,
            email
        )
        .fetch_one(self.pool)
        .await?;

        Ok(exists.unwrap_or(false))
    }

    pub async fn update_last_login(&self, user_id: i32) -> Result<()> {
        query!(
            r#"
            UPDATE users
            SET last_login_at = $1
            WHERE id = $2
            "#,
            Utc::now(),
            user_id
        )
        .execute(self.pool)
        .await
        .map(|_| ())
        .map_err(Into::into)
    }

    pub async fn update_password(&self, user_id: i32, new_hash: &str) -> Result<()> {
        query!(
            r#"
            UPDATE users
            SET password_hash = $1, updated_at = now()
            WHERE id = $2
            "#,
            new_hash,
            user_id
        )
        .execute(self.pool)
        .await
        .map(|_| ())
        .map_err(Into::into)
    }

    pub async fn soft_delete(&self, user_id: i32) -> Result<()> {
        query!(
            r#"
            UPDATE users
            SET deleted_at = now()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            user_id
        )
        .execute(self.pool)
        .await
        .map(|_| ())
        .map_err(Into::into)
    }
}
