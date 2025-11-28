use sqlx::PgPool;

pub struct UserCompanyRoleRepository<'a> {
    pool: &'a PgPool,
}

impl<'a> UserCompanyRoleRepository<'a> {
    pub fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }
}
