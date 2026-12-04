use async_trait::async_trait;

use super::repository_error::RepositoryError;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn exists_by_cpf(&self, cpf: &str) -> Result<bool, RepositoryError>;
    async fn exists_by_email(&self, email: &str) -> Result<bool, RepositoryError>;
}