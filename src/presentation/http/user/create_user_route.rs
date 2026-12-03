use axum::{routing::post, Router};

use super::create_user_handler::create_user_handler;

pub fn create_user_router() -> Router {
    Router::new().route("/user/create", post(create_user_handler))
}