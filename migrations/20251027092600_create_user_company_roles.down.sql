-- Drop trigger
DROP TRIGGER IF EXISTS tg_set_user_company_roles_updated_at ON user_company_roles;

-- Drop indexes
DROP INDEX IF EXISTS idx_ucr_user_company_not_deleted;
DROP INDEX IF EXISTS idx_ucr_role_not_deleted;
DROP INDEX IF EXISTS idx_ucr_company_not_deleted;
DROP INDEX IF EXISTS idx_ucr_user_not_deleted;
DROP INDEX IF EXISTS idx_user_company_roles_not_deleted;
DROP INDEX IF EXISTS idx_unique_active_user_company_role;

-- Drop table
DROP TABLE IF EXISTS use_company_roles;
