use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::{app::AppState, error::AppError};

pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok(Json(json!({ "status": "ok" })))
}
