use crate::domain::user::model::user::{NewUser, User};
use crate::domain::user::model::user_error::UserError;

pub fn create_user_use_case(input: NewUser) -> Result<User, UserError> {

    

    User::new(input)
}