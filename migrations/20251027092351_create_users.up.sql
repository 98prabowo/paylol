CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    email TEXT,
    password_hash TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ,
    restored_at TIMESTAMPTZ,
    last_login_at TIMESTAMPTZ,
    CHECK (
        (deleted_at IS NULL AND restored_at IS NULL)
        OR (deleted_at IS NOT NULL AND restored_at IS NULL)
        OR (deleted_at IS NULL AND restored_at IS NOT NULL)
    )
);

CREATE INDEX idx_users_not_deleted
ON users (id)
WHERE deleted_at IS NULL;

CREATE TRIGGER tg_set_users_updated_at
BEFORE UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER tg_soft_delete_cascade_users
BEFORE UPDATE ON users
FOR EACH ROW
WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL)
EXECUTE FUNCTION soft_delete_cascade();

CREATE TRIGGER tg_restore_soft_delete_cascade_users
BEFORE UPDATE ON users
FOR EACH ROW
WHEN (old.deleted_at IS NOT NULL AND new.deleted_at IS NULL)
EXECUTE FUNCTION restore_soft_delete_cascade();

CREATE CONSTRAINT TRIGGER tg_ensure_user_has_wallet
AFTER INSERT OR UPDATE ON users
DEFERRABLE INITIALLY DEFERRED
FOR EACH ROW
EXECUTE FUNCTION ensure_user_has_wallet();
