use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get},
};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

async fn healthz() -> &'static str {
    "ok"
}
async fn readyz(State(pool): State<PgPool>) -> Result<(), StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(|err| {
            tracing::warn!(error = %err, "Could not access postgres");
            StatusCode::SERVICE_UNAVAILABLE
        })?;
    Ok(())
}
