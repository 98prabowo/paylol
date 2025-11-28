-- Drop triggers
DROP TRIGGER IF EXISTS tg_restore_soft_delete_cascade_companies ON companies;
DROP TRIGGER IF EXISTS tg_soft_delete_cascade_companies ON companies;
DROP TRIGGER IF EXISTS tg_set_companies_updated_at ON companies;

-- Drop index
DROP INDEX IF EXISTS idx_companies_not_deleted;

-- Drop tabl
DROP TABLE IF EXISTS companies;
