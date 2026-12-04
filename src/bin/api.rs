use std::sync::Arc;

use sisgemat::infrastructure::database::postgres::connection::conector;
use sisgemat::infrastructure::database::postgres::user::postgres_user_repository::PostgresUserRepository;
use sisgemat::presentation::http::app_state::AppState;
use sisgemat::presentation::http::user::create_user_route::create_user_router;

#[tokio::main]
async fn main() {
    let pool = conector().await;

    let state = AppState {
        user_repository: Arc::new(PostgresUserRepository::new(pool)),
    };

    let app = create_user_router().with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("api ouvindo em http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}