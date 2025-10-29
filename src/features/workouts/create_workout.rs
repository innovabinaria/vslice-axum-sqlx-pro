use super::repo;
use crate::shared::{
    error::{AppError, AppResult},
    types::AppState,
};
use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use validator::Validate;

pub fn router() -> Router<AppState> {
    Router::new().route("/workouts", post(handle))
}

#[derive(Debug, Deserialize, Validate)]
struct CreateWorkoutRequest {
    #[validate(length(min = 3, max = 120))]
    name: String,
    #[validate(range(min = 1, max = 720))]
    minutes: i32,
    calories: Option<i32>,
}

#[derive(Debug, Serialize)]
struct CreateWorkoutResponse {
    id: uuid::Uuid,
}

async fn handle(
    State(state): State<AppState>,
    Json(payload): Json<CreateWorkoutRequest>,
) -> AppResult<Json<CreateWorkoutResponse>> {
    if let Err(e) = payload.validate() {
        return Err(AppError::Validation(e.to_string()));
    }
    let created = repo::create(
        &state.pool,
        &payload.name,
        payload.minutes,
        payload.calories,
    )
    .await?;
    Ok(Json(CreateWorkoutResponse { id: created.id }))
}
