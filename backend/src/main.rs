use daily_basis::{app, config::AppConfig, services::calendar_sync, state::AppState};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let config = AppConfig::from_env()?;
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&db).await?;
    let address = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, "Daily Basis API đang chạy");
    let state = AppState {
        db,
        config,
        http: reqwest::Client::new(),
    };
    tokio::spawn(calendar_sync::run_periodic_sync(state.clone()));
    axum::serve(listener, app(state)).await?;
    Ok(())
}
