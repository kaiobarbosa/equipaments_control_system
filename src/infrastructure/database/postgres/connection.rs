use sqlx::{PgPool, postgres::PgPoolOptions};
use dotenvy::dotenv;

pub async fn conector() -> PgPool {
    dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect with database")
}
