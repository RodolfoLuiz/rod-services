mod config;
mod http;

use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};

use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    rod_telemetry::init("rod-ai");

    let cfg = Config::from_env()?;
    let listener = TcpListener::bind(cfg.http_addr).await?;
    tracing::info!(addr = %cfg.http_addr, "listening");

    axum::serve(listener, http::router())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let mut sigterm = signal(SignalKind::terminate()).expect("failed to install SIGTERM handler");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => tracing::info!("Ctrl+C received"),
        _ = sigterm.recv() => tracing::info!("SIGTERM received"),
    }
    tracing::info!("shutting down");
}
