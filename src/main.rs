use touillebidouille::adapters::http::router;
use touillebidouille::adapters::sqlite::{SqliteLaundryCatalog, connect};
use touillebidouille::adapters::web;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let options = leptos::config::get_configuration(None)?.leptos_options;
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| options.site_addr.to_string());
    let pool = connect(&database_url).await?;
    let app = router(SqliteLaundryCatalog::new(pool.clone()))
        .merge(web::app(SqliteLaundryCatalog::new(pool), options));
    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
