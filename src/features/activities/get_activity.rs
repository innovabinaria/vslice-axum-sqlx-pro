use super::repo;
use crate::shared::{error::AppResult, types::AppState};
use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/activities/:id", get(handle))
}

async fn handle(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    let found = repo::get_by_id(&state.pool, id).await?;
    Ok(Json(serde_json::json!(found)))
}
