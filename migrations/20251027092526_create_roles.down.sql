-- Drop triggers
DROP TRIGGER IF EXISTS tg_restore_soft_delete_cascade_roles ON roles;
DROP TRIGGER IF EXISTS tg_soft_delete_cascade_roles ON roles;
DROP TRIGGER IF EXISTS tg_set_roles_updated_at ON roles;

-- Drop index
DROP INDEX IF EXISTS idx_roles_not_deleted;

-- Drop tables
DROP TABLE IF EXISTS roles;
