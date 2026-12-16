use chrono::{DateTime, Utc};
use sqlx::SqliteExecutor;

use crate::domain::list::List;

pub struct TokenMatch {
    pub id: i64,
    pub last_activity_at: i64,
}

pub async fn insert(
    db: impl SqliteExecutor<'_>,
    token_hash: &[u8],
    name: &str,
    region: &str,
) -> sqlx::Result<List> {
    sqlx::query_as!(
        List,
        r#"INSERT INTO lists (token_hash, name, region) VALUES (?, ?, ?)
           RETURNING name, region, created_at AS "created_at: DateTime<Utc>""#,
        token_hash,
        name,
        region
    )
    .fetch_one(db)
    .await
}

pub async fn find_by_token_hash(
    db: impl SqliteExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<Option<TokenMatch>> {
    sqlx::query_as!(
        TokenMatch,
        "SELECT id, last_activity_at FROM lists WHERE token_hash = ?",
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub async fn set_last_activity(
    db: impl SqliteExecutor<'_>,
    id: i64,
    timestamp: i64,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE lists SET last_activity_at = ? WHERE id = ?",
        timestamp,
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get(db: impl SqliteExecutor<'_>, id: i64) -> sqlx::Result<List> {
    sqlx::query_as!(
        List,
        r#"SELECT name, region, created_at AS "created_at: DateTime<Utc>"
           FROM lists WHERE id = ?"#,
        id
    )
    .fetch_one(db)
    .await
}

/// Updates the given fields; `None` keeps the current value.
pub async fn update(
    db: impl SqliteExecutor<'_>,
    id: i64,
    name: Option<&str>,
    region: Option<&str>,
) -> sqlx::Result<List> {
    sqlx::query_as!(
        List,
        r#"UPDATE lists SET name = coalesce(?, name), region = coalesce(?, region)
           WHERE id = ?
           RETURNING name, region, created_at AS "created_at: DateTime<Utc>""#,
        name,
        region,
        id
    )
    .fetch_one(db)
    .await
}

/// Deletes lists without activity since `before` (UC-25). Members, entries,
/// votes and ownerships go with them via `ON DELETE CASCADE`.
pub async fn delete_inactive(db: impl SqliteExecutor<'_>, before: i64) -> sqlx::Result<u64> {
    let result = sqlx::query!("DELETE FROM lists WHERE last_activity_at < ?", before)
        .execute(db)
        .await?;
    Ok(result.rows_affected())
}
