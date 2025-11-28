CREATE TABLE user_identities (
    id SERIAL PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    provider TEXT NOT NULL,       -- 'EMAIL', 'GOOGLE', 'APPLE'
    provider_id TEXT NOT NULL,    -- email or oauth subject id
    verified BOOLEAN NOT NULL DEFAULT FALSE,
    metadata JSONB,               -- extra info (e.g., profile data)
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ,
    restored_at TIMESTAMPTZ,
    UNIQUE (provider, provider_id),
    CHECK (
        (deleted_at IS NULL AND restored_at IS NULL)
        OR (deleted_at IS NOT NULL AND restored_at IS NULL)
        OR (deleted_at IS NULL AND restored_at IS NOT NULL)
    )
);

CREATE INDEX idx_users_identities_not_deleted
ON user_identities (id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_user_identities_user_id_not_deleted
ON user_identities (user_id)
WHERE deleted_at IS NULL;

CREATE TRIGGER tg_set_user_identities_updated_at
BEFORE UPDATE ON user_identities
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER tg_soft_delete_cascade_user_identities
BEFORE UPDATE ON user_identities
FOR EACH ROW
WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL)
EXECUTE FUNCTION soft_delete_cascade();

CREATE TRIGGER tg_restore_soft_delete_cascade_user_identities
BEFORE UPDATE ON user_identities
FOR EACH ROW
WHEN (old.deleted_at IS NOT NULL AND new.deleted_at IS NULL)
EXECUTE FUNCTION restore_soft_delete_cascade();
