use crate::error::AppError;

/// Dislike (−1), Like (+1) or Super Like (+2). Neutral is the absence of a vote.
pub fn value(value: i64) -> Result<i64, AppError> {
    match value {
        -1 | 1 | 2 => Ok(value),
        _ => Err(AppError::Validation("vote_invalid")),
    }
}
