use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::user::repository::repository_error::RepositoryError;
use crate::domain::user::repository::user_repository::UserRepository;

pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn exists_by_cpf(&self, cpf: &str) -> Result<bool, RepositoryError> {
        sqlx::query_scalar::<_, bool>(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE cpf = $1)"#)
            .bind(cpf)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Unexpected(e.to_string()))
    }

    async fn exists_by_email(&self, email: &str) -> Result<bool, RepositoryError> {
        sqlx::query_scalar::<_, bool>(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE email = $1)"#)
            .bind(email)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| RepositoryError::Unexpected(e.to_string()))
    }
}