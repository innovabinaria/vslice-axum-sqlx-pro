use super::repo;
use crate::shared::{
    error::{AppError, AppResult},
    types::AppState,
};
use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use validator::Validate;

pub fn router() -> Router<AppState> {
    Router::new().route("/activities", post(handle))
}

#[derive(Debug, Deserialize, Validate)]
struct CreateActivityRequest {
    #[validate(length(min = 3, max = 120))]
    title: String,
    distance_km: f32,
    #[serde(with = "time::serde::rfc3339")]
    started_at: OffsetDateTime,
}

#[derive(Debug, Serialize)]
struct CreateActivityResponse {
    id: uuid::Uuid,
}

async fn handle(
    State(state): State<AppState>,
    Json(payload): Json<CreateActivityRequest>,
) -> AppResult<Json<CreateActivityResponse>> {
    if let Err(e) = payload.validate() {
        return Err(AppError::Validation(e.to_string()));
    }
    let created = repo::create(
        &state.pool,
        &payload.title,
        payload.distance_km,
        payload.started_at,
    )
    .await?;
    Ok(Json(CreateActivityResponse { id: created.id }))
}
