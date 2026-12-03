use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

use crate::domain::user::model::user_error::UserError;

pub fn user_error_response(error: UserError) -> (StatusCode, Json<Value>) {
    let message = match error {
        UserError::EmptyName => "Name must not be empty",
        UserError::InvalidCpf => "Invalid CPF",
        UserError::InvalidEmail => "Invalid email format",
        UserError::InvalidPhone => "Invalid phone format",
    };

    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({
            "status": "error",
            "message": message
        })),
    )
}