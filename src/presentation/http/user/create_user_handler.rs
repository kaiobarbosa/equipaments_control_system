use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use super::create_user_dto::CreateUserDto;
use crate::domain::user::use_case::create_user_use_case::create_user_use_case;
use crate::presentation::error::user::user_error_response::user_error_response;
use crate::presentation::http::app_state::AppState;

pub async fn create_user_handler(
    State(state): State<AppState>,
    Json(dto): Json<CreateUserDto>,
) -> (StatusCode, Json<Value>) {
    match create_user_use_case(state.user_repository.as_ref(), dto.into()).await {
        Ok(user) => (
            StatusCode::OK,
            Json(json!({
                "status": "success",
                "message": "Valid and unique user data (not saved yet)",
                "user": {
                    "name": user.name(),
                    "warname": user.warname(),
                    "rank": user.rank(),
                    "om": user.om(),
                    "section": user.section(),
                    "phone": user.phone(),
                    "email": user.email(),
                    "role": format!("{:?}", user.role())
                }
            })),
        ),
        Err(error) => user_error_response(error),
    }
}