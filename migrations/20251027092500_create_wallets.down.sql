-- Drop triggers
DROP TRIGGER IF EXISTS tg_restore_soft_delete_cascade_user_wallets
ON user_wallets;
DROP TRIGGER IF EXISTS tg_soft_delete_cascade_user_wallets
ON user_wallets;
DROP TRIGGER IF EXISTS tg_set_user_wallets_updated_at
ON user_wallets;

-- Drop indexes
DROP INDEX IF EXISTS idx_user_wallets_user_id_not_deleted;
DROP INDEX IF EXISTS idx_users_wallets_not_deleted;

-- Drop tables
DROP TABLE IF EXISTS user_wallets;
