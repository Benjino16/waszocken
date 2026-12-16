use sqlx::SqliteExecutor;

pub struct VoteRow {
    pub entry_id: i64,
    pub member_id: i64,
    pub value: i64,
}

/// Votes on the list's entries that are not removed.
pub async fn for_list(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<Vec<VoteRow>> {
    sqlx::query_as!(
        VoteRow,
        "SELECT v.entry_id, v.member_id, v.value
         FROM votes v JOIN entries e ON e.id = v.entry_id
         WHERE e.list_id = ? AND e.removed_at IS NULL
         ORDER BY v.entry_id, v.member_id",
        list_id
    )
    .fetch_all(db)
    .await
}

/// Inserts or overwrites a vote. Only writes if the entry is in the list, not
/// removed and not played, and the member is in the list; returns whether it
/// wrote. Checking and writing in one statement avoids races.
pub async fn upsert(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
    value: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "INSERT INTO votes (entry_id, member_id, value)
         SELECT ?2, ?3, ?4
         WHERE EXISTS (SELECT 1 FROM entries
                       WHERE id = ?2 AND list_id = ?1
                         AND removed_at IS NULL AND played_at IS NULL)
           AND EXISTS (SELECT 1 FROM members WHERE id = ?3 AND list_id = ?1)
         ON CONFLICT (entry_id, member_id)
         DO UPDATE SET value = excluded.value, updated_at = unixepoch()",
        list_id,
        entry_id,
        member_id,
        value
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Deletes a vote under the same conditions as `upsert`; returns whether a
/// vote was deleted.
pub async fn delete(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM votes
         WHERE entry_id = ?2 AND member_id = ?3
           AND EXISTS (SELECT 1 FROM entries
                       WHERE id = ?2 AND list_id = ?1
                         AND removed_at IS NULL AND played_at IS NULL)",
        list_id,
        entry_id,
        member_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
