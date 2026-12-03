use sisgemat::infrastructure::database::postgres::connection::conector;

#[tokio::main]
async fn main() {
    let pool = conector().await;

    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .expect("Falha ao executar o teste de conexao com o banco de dados");

    println!("banco conectado");
}