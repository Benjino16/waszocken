use sqlx::SqlitePool;

use crate::{
    domain::{member::Member, text},
    error::{AppError, SqlxResultExt},
    repo,
};

const NAME_TAKEN: &str = "member_name_taken";

pub async fn list(db: &SqlitePool, list_id: i64) -> Result<Vec<Member>, AppError> {
    Ok(repo::members::list(db, list_id).await?)
}

/// UC-6. Names are unique per list, ignoring case and spacing.
pub async fn create(db: &SqlitePool, list_id: i64, name: &str) -> Result<Member, AppError> {
    let name = text::name(name)?;
    repo::members::insert(db, list_id, &name, &text::key(&name))
        .await
        .on_unique_violation(NAME_TAKEN)
}

/// UC-8. Same uniqueness rule as UC-6.
pub async fn rename(
    db: &SqlitePool,
    list_id: i64,
    member_id: i64,
    name: &str,
) -> Result<Member, AppError> {
    let name = text::name(name)?;
    repo::members::rename(db, list_id, member_id, &name, &text::key(&name))
        .await
        .on_unique_violation(NAME_TAKEN)?
        .ok_or(AppError::NotFound)
}

/// UC-9. Votes and ownerships go with the member; entries they added stay.
pub async fn remove(db: &SqlitePool, list_id: i64, member_id: i64) -> Result<(), AppError> {
    if repo::members::delete(db, list_id, member_id).await? {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}
