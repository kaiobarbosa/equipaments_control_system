use axum::{routing::post, Json, Router};
use serde_json::{json, Value};

async fn create_user(Json(user): Json<Value>) -> Json<Value> {
    Json(json!({
        "message": format!("Usuário {} criado com sucesso!", user["name"])
    }))
}

pub fn create_user_router() -> Router {
    Router::new()
    .route("/users/create",post(create_user))
}