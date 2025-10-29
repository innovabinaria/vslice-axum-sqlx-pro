use super::model::Workout;
use crate::shared::error::{AppError, AppResult};
use sqlx::{query, query_as, PgPool};
use uuid::Uuid;

pub async fn create(
    pool: &PgPool,
    name: &str,
    minutes: i32,
    calories: Option<i32>,
) -> AppResult<Workout> {
    let rec = query_as::<_, Workout>(
        r#"
        INSERT INTO workouts (id, name, minutes, calories, created_at)
        VALUES (gen_random_uuid(), $1, $2, $3, now())
        RETURNING id, name, minutes, calories, created_at
    "#,
    )
    .bind(name)
    .bind(minutes)
    .bind(calories)
    .fetch_one(pool)
    .await?;
    Ok(rec)
}

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> AppResult<Workout> {
    let rec = query_as::<_, Workout>(
        r#"
        SELECT id, name, minutes, calories, created_at
        FROM workouts WHERE id = $1
    "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    rec.ok_or(AppError::NotFound)
}

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    let rows = query(r#"DELETE FROM workouts WHERE id = $1"#)
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    if rows == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn list(pool: &PgPool, limit: i64, offset: i64) -> AppResult<Vec<Workout>> {
    let recs = query_as::<_, Workout>(
        r#"
        SELECT id, name, minutes, calories, created_at
        FROM workouts
        ORDER BY created_at DESC
        LIMIT $1 OFFSET $2
    "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    Ok(recs)
}
