use crate::shared::types::AppState;
use axum::Router;

pub mod activities;
pub mod workouts;

pub fn router() -> Router<AppState> {
    Router::<AppState>::new()
        .nest("/v1", activities::router())
        .nest("/v1", workouts::router())
}
