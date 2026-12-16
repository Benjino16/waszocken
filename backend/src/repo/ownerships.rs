use sqlx::SqliteExecutor;

pub struct OwnershipRow {
    pub entry_id: i64,
    pub member_id: i64,
}

/// Ownerships of the list's entries that are not removed.
pub async fn for_list(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
) -> sqlx::Result<Vec<OwnershipRow>> {
    sqlx::query_as!(
        OwnershipRow,
        "SELECT o.entry_id, o.member_id
         FROM ownerships o JOIN entries e ON e.id = o.entry_id
         WHERE e.list_id = ? AND e.removed_at IS NULL
         ORDER BY o.entry_id, o.member_id",
        list_id
    )
    .fetch_all(db)
    .await
}

/// Only writes if the entry is in the list and not removed, and the member is
/// in the list. Played entries are allowed (UC-21). Returns whether it wrote.
pub async fn insert(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "INSERT INTO ownerships (entry_id, member_id)
         SELECT ?2, ?3
         WHERE EXISTS (SELECT 1 FROM entries
                       WHERE id = ?2 AND list_id = ?1 AND removed_at IS NULL)
           AND EXISTS (SELECT 1 FROM members WHERE id = ?3 AND list_id = ?1)
         ON CONFLICT (entry_id, member_id) DO NOTHING",
        list_id,
        entry_id,
        member_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Returns whether an ownership was deleted.
pub async fn delete(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM ownerships
         WHERE entry_id = ?2 AND member_id = ?3
           AND EXISTS (SELECT 1 FROM entries
                       WHERE id = ?2 AND list_id = ?1 AND removed_at IS NULL)",
        list_id,
        entry_id,
        member_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
