mod config;
mod http;

use std::time::Duration;

use crate::config::Config;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    rod_telemetry::init("rod-supermarket-worker");

    let cfg = Config::from_env()?;

    let listener = TcpListener::bind(cfg.http_addr).await?;
    let pool_sql = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy(&cfg.database_url)?;

    axum::serve(listener, http::router(pool_sql))
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let mut sigterm = signal(SignalKind::terminate()).expect("failed to install SIGTERM handler");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Ctrl+C received");
        },
        _ = sigterm.recv() => {
            tracing::info!("SIGTERM received");
        }
    }
    tracing::info!("shutting down");
}
