use axum::{routing::post, Json, Router};
use serde_json::Value;

use crate::domain::user::use_case::create_user_use_case;

async fn create_user(Json(user): Json<Value>) -> Json<Value> {
    create_user_use_case::create_user_use_case(Json(user))
}


pub fn create_user_router() -> Router {
    Router::new()
    .route("/users/create",post(create_user))
}