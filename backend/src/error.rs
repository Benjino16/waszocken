/// Error type shared by all layers. The HTTP mapping lives in `api::error`.
///
/// Validation and conflict errors carry a stable, machine-readable code
/// (e.g. `member_name_taken`) that the frontend translates.
#[derive(Debug)]
pub enum AppError {
    Unauthorized,
    NotFound,
    Validation(&'static str),
    Conflict(&'static str),
    /// The game provider failed or is rate limiting us.
    ProviderUnavailable,
    Internal(anyhow::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Internal(other.into()),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Internal(err)
    }
}

pub trait SqlxResultExt<T> {
    /// Maps a UNIQUE constraint violation to `AppError::Conflict(code)`.
    fn on_unique_violation(self, code: &'static str) -> Result<T, AppError>;
}

impl<T> SqlxResultExt<T> for Result<T, sqlx::Error> {
    fn on_unique_violation(self, code: &'static str) -> Result<T, AppError> {
        self.map_err(|err| match err.as_database_error() {
            Some(db_err) if db_err.is_unique_violation() => AppError::Conflict(code),
            _ => err.into(),
        })
    }
}
