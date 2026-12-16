use sqlx::SqlitePool;

use crate::{
    domain::{
        list::{self, List},
        text, token,
    },
    error::AppError,
    repo,
};

/// `last_activity_at` is bumped at most once per this many seconds (UC-25).
const ACTIVITY_INTERVAL_SECS: i64 = 24 * 60 * 60;

/// UC-1. Returns the new token, which is never stored in plain text.
pub async fn create(
    db: &SqlitePool,
    name: &str,
    region: Option<&str>,
) -> Result<(String, List), AppError> {
    let name = text::name(name)?;
    let region = list::region(region.unwrap_or(list::DEFAULT_REGION))?;
    let (token, hash) = token::generate();

    let list = repo::lists::insert(db, &hash, &name, &region).await?;
    Ok((token, list))
}

/// UC-2, UC-25. Resolves a token to its list id and records activity.
pub async fn authenticate(db: &SqlitePool, token: &str) -> Result<i64, AppError> {
    let hash = token::hash(token);
    let list = repo::lists::find_by_token_hash(db, &hash)
        .await?
        .ok_or(AppError::NotFound)?;

    let now = chrono::Utc::now().timestamp();
    if now - list.last_activity_at >= ACTIVITY_INTERVAL_SECS {
        repo::lists::set_last_activity(db, list.id, now).await?;
    }

    Ok(list.id)
}

pub async fn get(db: &SqlitePool, list_id: i64) -> Result<List, AppError> {
    Ok(repo::lists::get(db, list_id).await?)
}

/// UC-4. A region change needs no further work here: prices for the new
/// region are missing and get fetched on the next access.
pub async fn update(
    db: &SqlitePool,
    list_id: i64,
    name: Option<&str>,
    region: Option<&str>,
) -> Result<List, AppError> {
    let name = name.map(text::name).transpose()?;
    let region = region.map(list::region).transpose()?;

    Ok(repo::lists::update(db, list_id, name.as_deref(), region.as_deref()).await?)
}
