use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::{
    api::auth::ListAccess, app::AppState, domain::member::Member, error::AppError, service,
};

#[derive(Debug, Deserialize)]
pub struct MemberInput {
    pub name: String,
}

pub async fn list(
    State(state): State<AppState>,
    access: ListAccess,
) -> Result<Json<Vec<Member>>, AppError> {
    Ok(Json(
        service::members::list(&state.db, access.list_id).await?,
    ))
}

pub async fn create(
    State(state): State<AppState>,
    access: ListAccess,
    Json(input): Json<MemberInput>,
) -> Result<(StatusCode, Json<Member>), AppError> {
    let member = service::members::create(&state.db, access.list_id, &input.name).await?;
    Ok((StatusCode::CREATED, Json(member)))
}

pub async fn rename(
    State(state): State<AppState>,
    access: ListAccess,
    Path(member_id): Path<i64>,
    Json(input): Json<MemberInput>,
) -> Result<Json<Member>, AppError> {
    let member =
        service::members::rename(&state.db, access.list_id, member_id, &input.name).await?;
    Ok(Json(member))
}

pub async fn remove(
    State(state): State<AppState>,
    access: ListAccess,
    Path(member_id): Path<i64>,
) -> Result<StatusCode, AppError> {
    service::members::remove(&state.db, access.list_id, member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};
    use sqlx::SqlitePool;

    use crate::test_util::{TestApp, create_list};

    async fn create_member(app: &TestApp, token: &str, name: &str) -> (StatusCode, Value) {
        app.request(
            Method::POST,
            "/api/list/members",
            Some(token),
            Some(json!({ "name": name })),
        )
        .await
    }

    #[sqlx::test]
    async fn create_and_list_members(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;

        let (status, body) = create_member(&app, &token, "  Zoe ").await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["name"], "Zoe");
        create_member(&app, &token, "anna").await;

        let (status, body) = app
            .request(Method::GET, "/api/list/members", Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        let names: Vec<_> = body
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["anna", "Zoe"]);
    }

    #[sqlx::test]
    async fn names_are_unique_per_list_ignoring_case_and_spacing(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;
        let other = create_list(&app, "Andere").await;

        create_member(&app, &token, "Jörg").await;
        create_member(&app, &token, "Max Mustermann").await;

        for name in ["JÖRG", " jörg ", "max   MUSTERMANN"] {
            let (status, body) = create_member(&app, &token, name).await;
            assert_eq!(status, StatusCode::CONFLICT, "{name}");
            assert_eq!(body["error"], "member_name_taken");
        }

        let (status, _) = create_member(&app, &other, "Jörg").await;
        assert_eq!(status, StatusCode::CREATED);
    }

    #[sqlx::test]
    async fn rename_applies_same_rules(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;
        let (_, joerg) = create_member(&app, &token, "Jörg").await;
        create_member(&app, &token, "Anna").await;
        let uri = format!("/api/list/members/{}", joerg["id"]);

        // Changing only the case of one's own name is fine.
        let (status, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "name": "JÖRG" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["name"], "JÖRG");

        let (status, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "name": "anna" })),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "member_name_taken");

        let (status, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "name": " " })),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "name_empty");
    }

    #[sqlx::test]
    async fn members_of_other_lists_are_not_found(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = create_list(&app, "Liste").await;
        let other = create_list(&app, "Andere").await;
        let (_, member) = create_member(&app, &other, "Jörg").await;
        let uri = format!("/api/list/members/{}", member["id"]);

        let (status, _) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "name": "X" })),
            )
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (status, _) = app.request(Method::DELETE, &uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[sqlx::test]
    async fn remove_deletes_votes_and_ownerships_but_keeps_entries(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let token = create_list(&app, "Liste").await;
        let (_, member) = create_member(&app, &token, "Jörg").await;
        let member_id = member["id"].as_i64().unwrap();

        sqlx::query(
            "INSERT INTO entries (list_id, title, title_key, added_by_member_id)
             VALUES (1, 'Valheim', 'valheim', ?)",
        )
        .bind(member_id)
        .execute(&db)
        .await
        .unwrap();
        sqlx::query("INSERT INTO votes (entry_id, member_id, value) VALUES (1, ?, 2)")
            .bind(member_id)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query("INSERT INTO ownerships (entry_id, member_id) VALUES (1, ?)")
            .bind(member_id)
            .execute(&db)
            .await
            .unwrap();

        let uri = format!("/api/list/members/{member_id}");
        let (status, _) = app.request(Method::DELETE, &uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let count = |sql: &'static str| {
            let db = db.clone();
            async move {
                sqlx::query_scalar::<_, i64>(sql)
                    .fetch_one(&db)
                    .await
                    .unwrap()
            }
        };
        assert_eq!(count("SELECT count(*) FROM votes").await, 0);
        assert_eq!(count("SELECT count(*) FROM ownerships").await, 0);
        assert_eq!(
            count("SELECT count(*) FROM entries WHERE added_by_member_id IS NULL").await,
            1
        );
    }
}
