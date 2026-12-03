use sisgemat::presentation::http::user::create_user_route::create_user_router;

#[tokio::main]
async fn main() {
    let app = create_user_router();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("api ouvindo em http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();

}