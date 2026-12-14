use touillebidouille::adapters::http::router;
use touillebidouille::adapters::sqlite::{SqliteLaundryCatalog, connect};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let pool = connect(&database_url).await?;
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, router(SqliteLaundryCatalog::new(pool))).await?;
    Ok(())
}
