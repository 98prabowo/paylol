CREATE TABLE user_company_roles (
    id SERIAL PRIMARY KEY,
    user_id INTEGER REFERENCES users (id) ON DELETE CASCADE,
    company_id INTEGER REFERENCES companies (id) ON DELETE CASCADE,
    role_id INTEGER REFERENCES roles (id) ON DELETE CASCADE,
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

CREATE UNIQUE INDEX idx_unique_active_user_company_role
ON user_company_roles (user_id, company_id, role_id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_user_company_roles_not_deleted
ON user_company_roles (id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_ucr_user_not_deleted
ON user_company_roles (user_id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_ucr_company_not_deleted
ON user_company_roles (company_id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_ucr_role_not_deleted
ON user_company_roles (role_id)
WHERE deleted_at IS NULL;

CREATE INDEX idx_ucr_user_company_not_deleted
ON user_company_roles (user_id, company_id)
WHERE deleted_at IS NULL;

CREATE TRIGGER tg_set_user_company_roles_updated_at
BEFORE UPDATE ON user_company_roles
FOR EACH ROW
EXECUTE FUNCTION update_updated_at_column();
