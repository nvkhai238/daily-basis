use crate::{error::AppError, state::AppState};
use axum::{extract::State, http::StatusCode, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub database: &'static str,
}

pub async fn health(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<HealthResponse>), AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok((
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok",
            database: "connected",
        }),
    ))
}
