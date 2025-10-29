mod create_workout;
mod delete_workout;
mod get_workout;
mod list_workouts;
mod model;
mod repo;

use crate::shared::types::AppState;
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::<AppState>::new()
        .merge(create_workout::router())
        .merge(get_workout::router())
        .merge(delete_workout::router())
        .merge(list_workouts::router())
}
