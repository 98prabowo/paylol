CREATE TABLE companies (
    id SERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ,
    restored_at TIMESTAMPTZ,
    CHECK (
        (deleted_at IS NULL AND restored_at IS NULL)
        OR (deleted_at IS NOT NULL AND restored_at IS NULL)
        OR (deleted_at IS NULL AND restored_at IS NOT NULL)
    )
);

CREATE INDEX idx_companies_not_deleted
ON companies (id)
WHERE deleted_at IS NULL;

CREATE TRIGGER tg_set_companies_updated_at
BEFORE UPDATE ON companies
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER tg_soft_delete_cascade_companies
BEFORE UPDATE ON companies
FOR EACH ROW
WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL)
EXECUTE FUNCTION soft_delete_cascade();

CREATE TRIGGER tg_restore_soft_delete_cascade_companies
BEFORE UPDATE ON companies
FOR EACH ROW
WHEN (old.deleted_at IS NOT NULL AND new.deleted_at IS NULL)
EXECUTE FUNCTION restore_soft_delete_cascade();
