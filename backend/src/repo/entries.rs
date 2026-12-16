use chrono::{DateTime, Utc};
use sqlx::SqliteExecutor;

use crate::domain::entry::Entry;

pub struct NewManualEntry<'a> {
    pub title: &'a str,
    pub title_key: &'a str,
    pub cover_url: Option<&'a str>,
    pub link_url: Option<&'a str>,
    pub note: Option<&'a str>,
    pub added_by: i64,
}

pub struct NewProviderEntry<'a> {
    pub provider: &'a str,
    pub external_id: &'a str,
    pub title: &'a str,
    pub title_key: &'a str,
    pub cover_url: Option<&'a str>,
    pub banner_url: Option<&'a str>,
    pub link_url: Option<&'a str>,
    pub added_by: i64,
}

pub struct EntryFields<'a> {
    pub title: &'a str,
    pub title_key: &'a str,
    pub cover_url: Option<&'a str>,
    pub link_url: Option<&'a str>,
    pub note: Option<&'a str>,
}

/// Entries that are not removed, unordered (see `domain::ranking::sort`).
pub async fn list_active(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<Vec<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"SELECT id, provider, external_id, title, cover_url, banner_url, link_url, note,
                  added_by_member_id AS added_by,
                  added_at AS "added_at: DateTime<Utc>",
                  played_at AS "played_at: DateTime<Utc>",
                  removed_at AS "removed_at: DateTime<Utc>"
           FROM entries
           WHERE list_id = ? AND removed_at IS NULL"#,
        list_id
    )
    .fetch_all(db)
    .await
}

/// Removed entries, most recently removed first.
pub async fn list_removed(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<Vec<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"SELECT id, provider, external_id, title, cover_url, banner_url, link_url, note,
                  added_by_member_id AS added_by,
                  added_at AS "added_at: DateTime<Utc>",
                  played_at AS "played_at: DateTime<Utc>",
                  removed_at AS "removed_at: DateTime<Utc>"
           FROM entries
           WHERE list_id = ? AND removed_at IS NOT NULL
           ORDER BY removed_at DESC, id DESC"#,
        list_id
    )
    .fetch_all(db)
    .await
}

/// Returns `None` if the entry does not exist in this list. Includes removed entries.
pub async fn get(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"SELECT id, provider, external_id, title, cover_url, banner_url, link_url, note,
                  added_by_member_id AS added_by,
                  added_at AS "added_at: DateTime<Utc>",
                  played_at AS "played_at: DateTime<Utc>",
                  removed_at AS "removed_at: DateTime<Utc>"
           FROM entries WHERE id = ? AND list_id = ?"#,
        id,
        list_id
    )
    .fetch_optional(db)
    .await
}

/// Returns `None` if `added_by` is not a member of this list. Checking and
/// inserting in one statement avoids a race with the member being removed.
pub async fn insert_manual(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry: NewManualEntry<'_>,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"INSERT INTO entries (list_id, title, title_key, cover_url, link_url, note, added_by_member_id)
           SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7
           WHERE EXISTS (SELECT 1 FROM members WHERE id = ?7 AND list_id = ?1)
           RETURNING id AS "id!", provider, external_id, title AS "title!",
                     cover_url, banner_url, link_url, note,
                     added_by_member_id AS added_by,
                     added_at AS "added_at!: DateTime<Utc>",
                     played_at AS "played_at: DateTime<Utc>",
                     removed_at AS "removed_at: DateTime<Utc>""#,
        list_id,
        entry.title,
        entry.title_key,
        entry.cover_url,
        entry.link_url,
        entry.note,
        entry.added_by
    )
    .fetch_optional(db)
    .await
}

/// Same as `insert_manual`, for a provider game.
pub async fn insert_provider(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    entry: NewProviderEntry<'_>,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"INSERT INTO entries
             (list_id, provider, external_id, title, title_key, cover_url, banner_url, link_url,
              added_by_member_id)
           SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9
           WHERE EXISTS (SELECT 1 FROM members WHERE id = ?9 AND list_id = ?1)
           RETURNING id AS "id!", provider, external_id, title AS "title!",
                     cover_url, banner_url, link_url, note,
                     added_by_member_id AS added_by,
                     added_at AS "added_at!: DateTime<Utc>",
                     played_at AS "played_at: DateTime<Utc>",
                     removed_at AS "removed_at: DateTime<Utc>""#,
        list_id,
        entry.provider,
        entry.external_id,
        entry.title,
        entry.title_key,
        entry.cover_url,
        entry.banner_url,
        entry.link_url,
        entry.added_by
    )
    .fetch_optional(db)
    .await
}

/// The list's entry for a provider game, including a removed one.
pub async fn find_by_provider(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    provider: &str,
    external_id: &str,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"SELECT id, provider, external_id, title, cover_url, banner_url, link_url, note,
                  added_by_member_id AS added_by,
                  added_at AS "added_at: DateTime<Utc>",
                  played_at AS "played_at: DateTime<Utc>",
                  removed_at AS "removed_at: DateTime<Utc>"
           FROM entries WHERE list_id = ? AND provider = ? AND external_id = ?"#,
        list_id,
        provider,
        external_id
    )
    .fetch_optional(db)
    .await
}

/// Overwrites the editable fields of an entry that is not removed.
pub async fn update_fields(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
    fields: EntryFields<'_>,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"UPDATE entries
           SET title = ?, title_key = ?, cover_url = ?, link_url = ?, note = ?
           WHERE id = ? AND list_id = ? AND removed_at IS NULL
           RETURNING id AS "id!", provider, external_id, title AS "title!",
                     cover_url, banner_url, link_url, note,
                     added_by_member_id AS added_by,
                     added_at AS "added_at!: DateTime<Utc>",
                     played_at AS "played_at: DateTime<Utc>",
                     removed_at AS "removed_at: DateTime<Utc>""#,
        fields.title,
        fields.title_key,
        fields.cover_url,
        fields.link_url,
        fields.note,
        id,
        list_id
    )
    .fetch_optional(db)
    .await
}

/// Sets or clears `played_at` of an entry that is not removed. An already
/// played entry keeps its original date.
pub async fn set_played(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
    played_at: Option<i64>,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"UPDATE entries
           SET played_at = CASE WHEN ?1 IS NULL THEN NULL ELSE coalesce(played_at, ?1) END
           WHERE id = ?2 AND list_id = ?3 AND removed_at IS NULL
           RETURNING id AS "id!", provider, external_id, title AS "title!",
                     cover_url, banner_url, link_url, note,
                     added_by_member_id AS added_by,
                     added_at AS "added_at!: DateTime<Utc>",
                     played_at AS "played_at: DateTime<Utc>",
                     removed_at AS "removed_at: DateTime<Utc>""#,
        played_at,
        id,
        list_id
    )
    .fetch_optional(db)
    .await
}

/// Soft-deletes an entry. Returns whether it exists in this list.
pub async fn remove(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
    removed_at: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE entries SET removed_at = coalesce(removed_at, ?) WHERE id = ? AND list_id = ?",
        removed_at,
        id,
        list_id
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn restore(
    db: impl SqliteExecutor<'_>,
    list_id: i64,
    id: i64,
) -> sqlx::Result<Option<Entry>> {
    sqlx::query_as!(
        Entry,
        r#"UPDATE entries SET removed_at = NULL
           WHERE id = ? AND list_id = ?
           RETURNING id AS "id!", provider, external_id, title AS "title!",
                     cover_url, banner_url, link_url, note,
                     added_by_member_id AS added_by,
                     added_at AS "added_at!: DateTime<Utc>",
                     played_at AS "played_at: DateTime<Utc>",
                     removed_at AS "removed_at: DateTime<Utc>""#,
        id,
        list_id
    )
    .fetch_optional(db)
    .await
}
