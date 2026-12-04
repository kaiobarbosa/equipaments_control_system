use axum::{routing::post, Router};

use super::create_user_handler::create_user_handler;
use crate::presentation::http::app_state::AppState;

pub fn create_user_router() -> Router<AppState> {
    Router::new().route("/users", post(create_user_handler))
}