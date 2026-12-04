use crate::domain::user::model::user_error::UserError;
use crate::domain::user::repository::repository_error::RepositoryError;

#[derive(Debug)]
pub enum CreateUserError {
    Validation(UserError),
    CpfAlreadyExists,
    EmailAlreadyExists,
    Repository(RepositoryError),
}

impl From<UserError> for CreateUserError {
    fn from(error: UserError) -> Self {
        CreateUserError::Validation(error)
    }
}

impl From<RepositoryError> for CreateUserError {
    fn from(error: RepositoryError) -> Self {
        CreateUserError::Repository(error)
    }
}