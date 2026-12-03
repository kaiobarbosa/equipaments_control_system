use axum::extract::Json;
use serde_json::{json, Value};

pub fn create_user_use_case(Json(user): Json<Value>) -> Json<Value> {
    
    Json(json!({
        "message": format!("Usuário {} criado com sucesso!", user["name"])
    }))
}