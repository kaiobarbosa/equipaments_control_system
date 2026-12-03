use axum::extract::Json;
use serde_json::{json, Value};

use crate::domain::user::model::verify_user_cpf;
use crate::domain::user::model::verify_email_format::email_validation;

pub fn create_user_use_case(Json(user): Json<Value>) -> Json<Value> {
    
    if !verify_user_cpf::verify_user_cpf(user["cpf"].as_str().unwrap_or_default()) {
        let response = json!({
            "status": "error",
            "message": "Invalid CPF"
        });
        return Json(response);
    }else if !email_validation(user["email"].as_str().unwrap_or_default()) {
        let response = json!({
            "status": "error",
            "message": "Invalid email format"
        });
        return Json(response);
    }

    let response = json!({
        "status": "success",
        "message": "User created successfully",
        "user": user
    });

    Json(response)
}