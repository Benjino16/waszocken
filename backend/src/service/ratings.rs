//! Votes (UC-16, UC-17) and ownership (UC-18).

use sqlx::SqlitePool;

use crate::{
    domain::vote,
    error::AppError,
    repo::{self, entries},
};

/// UC-16. A new vote overwrites the member's previous one.
pub async fn vote(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
    value: i64,
) -> Result<(), AppError> {
    let value = vote::value(value)?;
    if repo::votes::upsert(db, list_id, entry_id, member_id, value).await? {
        Ok(())
    } else {
        rejection(db, list_id, entry_id, member_id, true).await
    }
}

/// UC-17. Back to neutral.
pub async fn unvote(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
) -> Result<(), AppError> {
    if repo::votes::delete(db, list_id, entry_id, member_id).await? {
        Ok(())
    } else {
        rejection(db, list_id, entry_id, member_id, true).await
    }
}

/// UC-18. Also allowed on played entries.
pub async fn set_owned(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
    owned: bool,
) -> Result<(), AppError> {
    let changed = if owned {
        repo::ownerships::insert(db, list_id, entry_id, member_id).await?
    } else {
        repo::ownerships::delete(db, list_id, entry_id, member_id).await?
    };
    if changed {
        Ok(())
    } else {
        rejection(db, list_id, entry_id, member_id, false).await
    }
}

/// Called when a write changed nothing: finds out whether that was a
/// rejection or simply a no-op (e.g. removing a vote that did not exist).
async fn rejection(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    member_id: i64,
    votes_frozen_when_played: bool,
) -> Result<(), AppError> {
    let entry = entries::get(db, list_id, entry_id)
        .await?
        .filter(|entry| entry.removed_at.is_none())
        .ok_or(AppError::NotFound)?;
    if votes_frozen_when_played && entry.played_at.is_some() {
        return Err(AppError::Conflict("entry_played"));
    }
    if !repo::members::exists(db, list_id, member_id).await? {
        return Err(AppError::Validation("member_unknown"));
    }
    Ok(())
}
