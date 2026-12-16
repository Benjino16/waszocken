use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use crate::{app::AppState, error::AppError, service};

/// Access to a list, resolved from the `Authorization: Bearer <token>` header.
/// Rejects with 401 if the header is missing and 404 if the token is unknown.
pub struct ListAccess {
    pub list_id: i64,
}

impl FromRequestParts<AppState> for ListAccess {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, AppError> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let list_id = service::lists::authenticate(&state.db, token.trim()).await?;
        Ok(Self { list_id })
    }
}
