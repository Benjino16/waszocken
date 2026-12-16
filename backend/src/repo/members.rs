use chrono::{DateTime, Utc};
use sqlx::SqliteExecutor;

use crate::domain::member::Member;

pub async fn list(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<Vec<Member>> {
    sqlx::query_as!(
        Member,
        r#"SELECT id, name, created_at AS "created_at: DateTime<Utc>"
           FROM members WHERE list_id = ? ORDER BY name_key"#,
        list_id
    )
    .fetch_all(db)
    .await
}

pub async fn insert(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    name: &str,
    name_key: &str,
) -> sqlx::Result<Member> {
    sqlx::query_as!(
        Member,
        r#"INSERT INTO members (list_id, name, name_key) VALUES (?, ?, ?)
           RETURNING id AS "id!", name, created_at AS "created_at: DateTime<Utc>""#,
        list_id,
        name,
        name_key
    )
    .fetch_one(db)
    .await
}

/// Returns `None` if the member does not exist in this list.
pub async fn rename(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
    name: &str,
    name_key: &str,
) -> sqlx::Result<Option<Member>> {
    sqlx::query_as!(
        Member,
        r#"UPDATE members SET name = ?, name_key = ?
           WHERE id = ? AND list_id = ?
           RETURNING id, name, created_at AS "created_at: DateTime<Utc>""#,
        name,
        name_key,
        id,
        list_id
    )
    .fetch_optional(db)
    .await
}

/// Votes and ownerships cascade; entries keep `added_by_member_id = NULL`.
/// Returns whether a member was deleted.
pub async fn delete(db: impl SqliteExecutor<'_>, list_id: i64, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM members WHERE id = ? AND list_id = ?",
        id,
        list_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn exists(db: impl SqliteExecutor<'_>, list_id: i64, id: i64) -> sqlx::Result<bool> {
    let found = sqlx::query_scalar!(
        "SELECT 1 FROM members WHERE id = ? AND list_id = ?",
        id,
        list_id
    )
    .fetch_optional(db)
    .await?;
    Ok(found.is_some())
}

pub async fn count(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<i64> {
    sqlx::query_scalar!("SELECT count(*) FROM members WHERE list_id = ?", list_id)
        .fetch_one(db)
        .await
}
