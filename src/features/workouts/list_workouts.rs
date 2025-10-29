use super::repo;
use crate::shared::{error::AppResult, types::AppState};
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;

pub fn router() -> Router<AppState> {
    Router::new().route("/workouts", get(handle))
}

#[derive(Deserialize)]
struct ListParams {
    limit: Option<i64>,
    offset: Option<i64>,
}

async fn handle(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Json<serde_json::Value>> {
    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let offset = params.offset.unwrap_or(0).max(0);
    let items = repo::list(&state.pool, limit, offset).await?;
    Ok(Json(serde_json::json!(items)))
}
