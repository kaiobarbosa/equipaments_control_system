use super::create_user_error::CreateUserError;
use crate::domain::user::model::user::{NewUser, User};
use crate::domain::user::repository::user_repository::UserRepository;

pub async fn create_user_use_case(repository: &dyn UserRepository,input: NewUser,) -> Result<User, CreateUserError> {
    
    let user = User::new(input)?;

    // 2. Unicidade: pergunta ao repository
    if repository.exists_by_cpf(user.cpf()).await? {
        return Err(CreateUserError::CpfAlreadyExists);
    }

    if let Some(email) = user.email() {
        if repository.exists_by_email(email).await? {
            return Err(CreateUserError::EmailAlreadyExists);
        }
    }

    Ok(user)
}