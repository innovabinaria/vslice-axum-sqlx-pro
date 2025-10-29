use super::repo;
use crate::shared::{error::AppResult, types::AppState};
use axum::{
    extract::{Path, State},
    routing::delete,
    Router,
};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/workouts/:id", delete(handle))
}

async fn handle(State(state): State<AppState>, Path(id): Path<Uuid>) -> AppResult<()> {
    repo::delete(&state.pool, id).await?;
    Ok(())
}
