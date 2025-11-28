-- Drop triggers
DROP TRIGGER IF EXISTS tg_ensure_user_has_wallet ON users;
DROP TRIGGER IF EXISTS tg_restore_soft_delete_cascade_users ON users;
DROP TRIGGER IF EXISTS tg_soft_delete_cascade_users ON users;
DROP TRIGGER IF EXISTS tg_set_users_updated_at ON users;

-- Drop indexes
DROP INDEX IF EXISTS idx_users_not_deleted;

-- Drop tables
DROP TABLE IF EXISTS users;
