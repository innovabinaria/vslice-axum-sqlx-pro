use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct Activity {
    pub id: Uuid,
    pub title: String,
    pub distance_km: f32,
    pub started_at: OffsetDateTime,
    pub created_at: OffsetDateTime,
}
