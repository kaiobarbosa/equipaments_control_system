use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

use crate::domain::user::model::user_error::UserError;
use crate::domain::user::use_case::create_user_error::CreateUserError;

pub fn user_error_response(error: CreateUserError) -> (StatusCode, Json<Value>) {
    let (status, message) = match error {
        CreateUserError::Validation(e) => {
            (StatusCode::UNPROCESSABLE_ENTITY, validation_message(e))
        }
        CreateUserError::CpfAlreadyExists => (StatusCode::CONFLICT, "CPF already registered"),
        CreateUserError::EmailAlreadyExists => (StatusCode::CONFLICT, "Email already registered"),
        CreateUserError::Repository(e) => {
            // O detalhe vai só para o log, nunca para o cliente
            eprintln!("repository error: {:?}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
        }
    };

    (
        status,
        Json(json!({ "status": "error", "message": message })),
    )
}

fn validation_message(error: UserError) -> &'static str {
    match error {
        UserError::EmptyName => "Name must not be empty",
        UserError::InvalidCpf => "Invalid CPF",
        UserError::InvalidEmail => "Invalid email format",
        UserError::InvalidPhone => "Invalid phone format",
    }
}