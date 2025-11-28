-- Drop triggers
DROP TRIGGER IF EXISTS tg_restore_soft_delete_cascade_user_identities ON user_identities;
DROP TRIGGER IF EXISTS tg_soft_delete_cascade_user_identities ON user_identities;
DROP TRIGGER IF EXISTS tg_set_user_identities_updated_at ON user_identities;

-- Drop indexes
DROP INDEX IF EXISTS idx_user_identities_user_id_not_deleted;
DROP INDEX IF EXISTS idx_users_identities_not_deleted;

-- Drop tables
DROP TABLE IF EXISTS user_identities;
