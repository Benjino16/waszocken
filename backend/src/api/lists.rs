use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::{api::auth::ListAccess, app::AppState, domain::list::List, error::AppError, service};

#[derive(Debug, Deserialize)]
pub struct CreateList {
    pub name: String,
    pub region: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreatedList {
    /// Shown once; only its hash is stored.
    pub token: String,
    pub list: List,
}

#[derive(Debug, Deserialize)]
pub struct UpdateList {
    pub name: Option<String>,
    pub region: Option<String>,
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateList>,
) -> Result<(StatusCode, Json<CreatedList>), AppError> {
    let (token, list) =
        service::lists::create(&state.db, &input.name, input.region.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(CreatedList { token, list })))
}

pub async fn get(
    State(state): State<AppState>,
    access: ListAccess,
) -> Result<Json<List>, AppError> {
    Ok(Json(service::lists::get(&state.db, access.list_id).await?))
}

pub async fn update(
    State(state): State<AppState>,
    access: ListAccess,
    Json(input): Json<UpdateList>,
) -> Result<Json<List>, AppError> {
    let list = service::lists::update(
        &state.db,
        access.list_id,
        input.name.as_deref(),
        input.region.as_deref(),
    )
    .await?;
    Ok(Json(list))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode, header::REFERRER_POLICY};
    use serde_json::json;
    use sqlx::SqlitePool;

    use crate::{
        domain::token,
        test_util::{TestApp, create_list},
    };

    #[sqlx::test]
    async fn create_trims_name_and_defaults_region(db: SqlitePool) {
        let app = TestApp::new(db);
        let (status, body) = app
            .request(
                Method::POST,
                "/api/lists",
                None,
                Some(json!({ "name": "  Spieleabend  " })),
            )
            .await;

        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["list"]["name"], "Spieleabend");
        assert_eq!(body["list"]["region"], "US");
        assert_eq!(body["token"].as_str().unwrap().len(), 43);
    }

    #[sqlx::test]
    async fn create_rejects_invalid_input(db: SqlitePool) {
        let app = TestApp::new(db);
        for (input, code) in [
            (json!({ "name": "   " }), "name_empty"),
            (json!({ "name": "x".repeat(101) }), "name_too_long"),
            (
                json!({ "name": "Liste", "region": "DEU" }),
                "region_invalid",
            ),
            (json!({ "name": "Liste", "region": "1A" }), "region_invalid"),
        ] {
            let (status, body) = app
                .request(Method::POST, "/api/lists", None, Some(input.clone()))
                .await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{input}");
            assert_eq!(body["error"], code, "{input}");
        }
    }

    #[sqlx::test]
    async fn token_is_stored_only_as_hash(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let token = create_list(&app, "Liste").await;

        let stored: Vec<u8> = sqlx::query_scalar("SELECT token_hash FROM lists")
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(stored, token::hash(&token));
        assert_ne!(stored, token.as_bytes());
    }

    #[sqlx::test]
    async fn get_requires_valid_token(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;

        let (status, body) = app
            .request(Method::GET, "/api/list", Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["name"], "Liste");

        let (status, _) = app.request(Method::GET, "/api/list", None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (unknown, _) = token::generate();
        let (status, _) = app
            .request(Method::GET, "/api/list", Some(&unknown), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[sqlx::test]
    async fn update_changes_name_and_region(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;

        let (status, body) = app
            .request(
                Method::PATCH,
                "/api/list",
                Some(&token),
                Some(json!({ "region": "us" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["name"], "Liste");
        assert_eq!(body["region"], "US");

        let (status, body) = app
            .request(
                Method::PATCH,
                "/api/list",
                Some(&token),
                Some(json!({ "name": " Neu " })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["name"], "Neu");
        assert_eq!(body["region"], "US");
    }

    #[sqlx::test]
    async fn access_bumps_last_activity_at_most_daily(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let token = create_list(&app, "Liste").await;
        let last_activity = || async {
            sqlx::query_scalar::<_, i64>("SELECT last_activity_at FROM lists")
                .fetch_one(&db)
                .await
                .unwrap()
        };

        // Recent activity is left alone.
        sqlx::query("UPDATE lists SET last_activity_at = unixepoch() - 3600")
            .execute(&db)
            .await
            .unwrap();
        let before = last_activity().await;
        app.request(Method::GET, "/api/list", Some(&token), None)
            .await;
        assert_eq!(last_activity().await, before);

        // Activity older than a day is bumped.
        sqlx::query("UPDATE lists SET last_activity_at = unixepoch() - 2 * 86400")
            .execute(&db)
            .await
            .unwrap();
        app.request(Method::GET, "/api/list", Some(&token), None)
            .await;
        let now = chrono::Utc::now().timestamp();
        assert!(now - last_activity().await < 5);
    }

    #[sqlx::test]
    async fn create_is_rate_limited(db: SqlitePool) {
        let app = TestApp::new(db);
        for _ in 0..5 {
            create_list(&app, "Liste").await;
        }
        let (status, body) = app
            .request(
                Method::POST,
                "/api/lists",
                None,
                Some(json!({ "name": "Liste" })),
            )
            .await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(body["error"], "too_many_requests");
    }

    #[sqlx::test]
    async fn responses_set_referrer_policy(db: SqlitePool) {
        let app = TestApp::new(db);
        let response = app.raw(Method::GET, "/api/health", None, None).await;
        assert_eq!(response.headers()[REFERRER_POLICY], "no-referrer");
    }
}
