mod create_activity;
mod get_activity;
mod model;
mod repo;

use crate::shared::types::AppState;
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::<AppState>::new()
        .merge(get_activity::router())
        .merge(create_activity::router())
}
