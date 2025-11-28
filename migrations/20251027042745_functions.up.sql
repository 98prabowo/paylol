-- Automatically update "updated_at" column on row updates
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
DECLARE
  old_body jsonb;
  new_body jsonb;
BEGIN
  -- Convert row to jsonb and strip lifecycle fields we don't care about
  old_body := to_jsonb(OLD) - 'updated_at' - 'deleted_at' - 'restored_at';
  new_body := to_jsonb(NEW) - 'updated_at' - 'deleted_at' - 'restored_at';

  -- Skip updating "updated_at" if nothing but lifecycle fields changed
  IF old_body = new_body THEN
    RETURN NEW;
  END IF;
  
  NEW.updated_at := NOW();
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Soft delete cascade for related "user_company_roles"
CREATE OR REPLACE FUNCTION soft_delete_cascade()
RETURNS TRIGGER AS $$
BEGIN
  IF current_setting('app.cascade_context', true) = '1' THEN
    RETURN NEW;
  END IF;

  IF TG_OP = 'UPDATE' AND OLD.deleted_at IS NOT NULL THEN
    RETURN NEW;
  END IF;

  IF OLD.deleted_at IS NULL AND NEW.deleted_at IS NOT NULL THEN
    CASE TG_TABLE_NAME
      WHEN 'users' THEN
        UPDATE user_identities
        SET deleted_at = NOW()
        WHERE user_id = OLD.id AND deleted_at IS NULL;

        UPDATE user_wallets
        SET deleted_at = NOW()
        WHERE user_id = OLD.id AND deleted_at IS NULL;

        UPDATE user_company_roles
        SET deleted_at = NOW()
        WHERE user_id = OLD.id AND deleted_at IS NULL;

      WHEN 'companies' THEN
        UPDATE user_company_roles
        SET deleted_at = NOW()
        WHERE company_id = OLD.id AND deleted_at IS NULL;
      
      WHEN 'roles' THEN
        UPDATE user_company_roles
        SET deleted_at = NOW()
        WHERE role_id = OLD.id AND deleted_at IS NULL;
    END CASE;
  END IF;
  RETURN NEW;
END
$$ LANGUAGE plpgsql;

-- Restore soft delete
CREATE OR REPLACE FUNCTION restore_soft_delete_cascade()
RETURNS TRIGGER AS $$
BEGIN
  IF OLD.deleted_at IS NOT NULL AND NEW.deleted_at IS NULL THEN
    CASE TG_TABLE_NAME
      WHEN 'users' THEN
        UPDATE user_identities
        SET deleted_at = NULL, updated_at = NOW(), restored_at = NOW()
        WHERE user_id = OLD.id;

        UPDATE user_wallets
        SET deleted_at = NULL, updated_at = NOW(), restored_at = NOW()
        WHERE user_id = OLD.id;

        UPDATE user_company_roles
        SET deleted_at = NULL, updated_at = NOW(), restored_at = NOW()
        WHERE user_id = OLD.id
        AND user_id IN (SELECT id FROM users WHERE deleted_at IS NULL)
        AND company_id IN (SELECT id FROM companies where deleted_at IS NULL)
        AND role_id IN (SELECT id FROM roles where deleted_at IS NULL);

      WHEN 'companies' THEN
        UPDATE user_company_roles
        SET deleted_at = NULL, updated_at = NOW(), restored_at = NOW()
        WHERE company_id= OLD.id
        AND user_id IN (SELECT id FROM users WHERE deleted_at IS NULL)
        AND company_id IN (SELECT id FROM companies where deleted_at IS NULL)
        AND role_id IN (SELECT id FROM roles where deleted_at IS NULL);
      
      WHEN 'roles' THEN
        UPDATE user_company_roles
        SET deleted_at = NULL, updated_at = NOW(), restored_at = NOW()
        WHERE role_id = OLD.id
        AND user_id IN (SELECT id FROM users WHERE deleted_at IS NULL)
        AND company_id IN (SELECT id FROM companies where deleted_at IS NULL)
        AND role_id IN (SELECT id FROM roles where deleted_at IS NULL);
    END CASE;
  END IF;
  RETURN NEW;
END
$$ LANGUAGE plpgsql;

-- Required wallet for "users"
CREATE OR REPLACE FUNCTION ensure_user_has_wallet()
RETURNS TRIGGER AS $$
BEGIN
  IF NEW.deleted_at IS NULL AND NOT EXISTS (
    SELECT 1 FROM user_wallets uw
    WHERE uw.user_id = NEW.id AND uw.deleted_at IS NULL
  ) THEN
    RAISE EXCEPTION 'User % must have at least one active wallet', NEW.id;
  END IF;
  RETURN NEW;
END
$$ LANGUAGE plpgsql;
