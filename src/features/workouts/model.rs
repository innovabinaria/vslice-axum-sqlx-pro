use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct Workout {
    pub id: Uuid,
    pub name: String,
    pub minutes: i32,
    pub calories: Option<i32>,
    pub created_at: OffsetDateTime,
}
