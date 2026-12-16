use sqlx::SqlitePool;

use crate::{
    error::AppError,
    provider::{GameProvider, GameSummary},
    repo,
};

const MIN_QUERY_LEN: usize = 2;
const MAX_QUERY_LEN: usize = 100;

/// UC-10. Searches the provider in the list's region.
pub async fn search(
    db: &SqlitePool,
    provider: &dyn GameProvider,
    list_id: i64,
    query: &str,
) -> Result<Vec<GameSummary>, AppError> {
    let query = query.trim();
    let len = query.chars().count();
    if len < MIN_QUERY_LEN {
        return Err(AppError::Validation("query_too_short"));
    }
    if len > MAX_QUERY_LEN {
        return Err(AppError::Validation("query_too_long"));
    }

    let region = repo::lists::get(db, list_id).await?.region;
    Ok(provider.search(query, &region).await?)
}
