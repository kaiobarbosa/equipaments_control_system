use std::sync::Arc;

use crate::domain::user::repository::user_repository::UserRepository;

#[derive(Clone)]
pub struct AppState {
    pub user_repository: Arc<dyn UserRepository>,
}