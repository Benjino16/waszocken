use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::error::AppError;

/// Used when a list is created without a region; the frontend normally sends
/// the browser's.
pub const DEFAULT_REGION: &str = "US";

#[derive(Debug, Serialize)]
pub struct List {
    pub name: String,
    pub region: String,
    pub created_at: DateTime<Utc>,
}

/// Normalizes an ISO 3166-1 alpha-2 country code to upper case.
pub fn region(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.len() != 2 || !value.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(AppError::Validation("region_invalid"));
    }
    Ok(value.to_ascii_uppercase())
}
