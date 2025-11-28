use sqlx::{PgPool, Postgres, Transaction, query_as};

use crate::{
    models::{UserWallet, WalletBlockchain, WalletCustody},
    repositories::Result,
};

pub struct WalletRepository<'a> {
    pool: &'a PgPool,
}

impl<'a> WalletRepository<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &'a PgPool {
        self.pool
    }

    pub async fn create_wallet_tx(
        &self,
        tx: &mut Transaction<'a, Postgres>,
        user_id: i32,
        wallet_address: &str,
        blockchain: Option<WalletBlockchain>,
        custody: Option<WalletCustody>,
    ) -> Result<UserWallet> {
        let blockchain = blockchain.unwrap_or(WalletBlockchain::Solana);
        let custody = custody.unwrap_or(WalletCustody::Generated);

        query_as!(
            UserWallet,
            r#"
            INSERT INTO user_wallets (user_id, address, blockchain, custody)
            VALUES ($1, $2, $3, $4)
            RETURNING
                id,
                user_id,
                address,
                blockchain as "blockchain: WalletBlockchain",
                custody as "custody: WalletCustody",
                created_at,
                updated_at,
                deleted_at,
                restored_at
            "#,
            user_id,
            wallet_address,
            blockchain as WalletBlockchain,
            custody as WalletCustody
        )
        .fetch_one(&mut **tx)
        .await
        .map_err(Into::into)
    }
}
