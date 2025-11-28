CREATE TABLE user_wallets (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    address TEXT NOT NULL UNIQUE,
    blockchain TEXT NOT NULL DEFAULT 'SOLANA',
    custody WALLET_CUSTODY NOT NULL DEFAULT 'GENERATED',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ,
    restored_at TIMESTAMPTZ
);

CREATE INDEX idx_users_wallets_not_deleted
ON user_wallets (id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_user_wallets_user_id_not_deleted
ON user_wallets (user_id)
WHERE deleted_at IS NULL;

CREATE TRIGGER tg_set_user_wallets_updated_at
BEFORE UPDATE ON user_wallets
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER tg_soft_delete_cascade_user_wallets
BEFORE UPDATE ON user_wallets
FOR EACH ROW
WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL)
EXECUTE FUNCTION soft_delete_cascade();

CREATE TRIGGER tg_restore_soft_delete_cascade_user_wallets
BEFORE UPDATE ON user_wallets
FOR EACH ROW
WHEN (old.deleted_at IS NOT NULL AND new.deleted_at IS NULL)
EXECUTE FUNCTION restore_soft_delete_cascade();
