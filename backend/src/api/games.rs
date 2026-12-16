use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;

use crate::{
    api::auth::ListAccess, app::AppState, error::AppError, provider::GameSummary, service,
};

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn search(
    State(state): State<AppState>,
    access: ListAccess,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Vec<GameSummary>>, AppError> {
    let games =
        service::games::search(&state.db, state.provider.as_ref(), access.list_id, &query.q)
            .await?;
    Ok(Json(games))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use sqlx::SqlitePool;

    use crate::{
        provider::mock::Failure,
        test_util::{TestApp, create_list},
    };

    #[sqlx::test]
    async fn search_returns_provider_games(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;

        let (status, body) = app
            .request(Method::GET, "/api/list/search?q=val", Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body[0]["external_id"], "892970");
        assert_eq!(body[0]["title"], "Valheim");

        let (status, body) = app
            .request(
                Method::GET,
                "/api/list/search?q=%20v%20",
                Some(&token),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "query_too_short");
    }

    #[sqlx::test]
    async fn provider_failures_are_reported(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;
        app.provider.set_failure(Some(Failure::Unavailable));

        let (status, body) = app
            .request(Method::GET, "/api/list/search?q=val", Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["error"], "provider_unavailable");
    }
}
