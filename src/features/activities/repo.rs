use super::model::Activity;
use crate::shared::error::{AppError, AppResult};
use sqlx::{query_as, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> AppResult<Activity> {
    let rec = query_as::<_, Activity>(
        r#"
        SELECT id, title, distance_km, started_at, created_at
        FROM activities WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    rec.ok_or(AppError::NotFound)
}

pub async fn create(
    pool: &PgPool,
    title: &str,
    distance_km: f32,
    started_at: OffsetDateTime,
) -> AppResult<Activity> {
    let rec = query_as::<_, Activity>(
        r#"
        INSERT INTO activities (id, title, distance_km, started_at, created_at)
        VALUES (gen_random_uuid(), $1, $2, $3, now())
        RETURNING id, title, distance_km, started_at, created_at
        "#,
    )
    .bind(title)
    .bind(distance_km)
    .bind(started_at)
    .fetch_one(pool)
    .await?;

    Ok(rec)
}
