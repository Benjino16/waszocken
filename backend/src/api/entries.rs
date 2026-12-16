use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Deserializer};

use crate::{
    api::auth::ListAccess,
    app::AppState,
    domain::entry::{Entry, EntryView},
    error::AppError,
    service::{self, entries::Changes, entries::NewManual},
};

#[derive(Debug, Deserialize)]
pub struct CreateFromProvider {
    pub external_id: String,
    /// Member adding the entry.
    pub added_by: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateManual {
    pub title: String,
    pub cover_url: Option<String>,
    pub link_url: Option<String>,
    pub note: Option<String>,
    /// Member adding the entry.
    pub added_by: i64,
}

/// Absent fields are kept, `null` clears optional ones.
#[derive(Debug, Deserialize)]
pub struct UpdateEntry {
    pub title: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub cover_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub link_url: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub note: Option<Option<String>>,
}

/// Distinguishes `null` (`Some(None)`) from an absent field (`None`, via `default`).
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

pub async fn list_active(
    State(state): State<AppState>,
    access: ListAccess,
) -> Result<Json<Vec<EntryView>>, AppError> {
    Ok(Json(
        service::entries::list_active(
            &state.db,
            state.provider.as_ref(),
            &state.price_queue,
            access.list_id,
        )
        .await?,
    ))
}

pub async fn list_removed(
    State(state): State<AppState>,
    access: ListAccess,
) -> Result<Json<Vec<Entry>>, AppError> {
    Ok(Json(
        service::entries::list_removed(&state.db, access.list_id).await?,
    ))
}

pub async fn create_from_provider(
    State(state): State<AppState>,
    access: ListAccess,
    Json(input): Json<CreateFromProvider>,
) -> Result<(StatusCode, Json<Entry>), AppError> {
    let entry = service::entries::create_from_provider(
        &state.db,
        state.provider.as_ref(),
        access.list_id,
        &input.external_id,
        input.added_by,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

pub async fn create_manual(
    State(state): State<AppState>,
    access: ListAccess,
    Json(input): Json<CreateManual>,
) -> Result<(StatusCode, Json<Entry>), AppError> {
    let new = NewManual {
        title: &input.title,
        cover_url: input.cover_url.as_deref(),
        link_url: input.link_url.as_deref(),
        note: input.note.as_deref(),
        added_by: input.added_by,
    };
    let entry = service::entries::create_manual(&state.db, access.list_id, new).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

pub async fn update(
    State(state): State<AppState>,
    access: ListAccess,
    Path(entry_id): Path<i64>,
    Json(input): Json<UpdateEntry>,
) -> Result<Json<Entry>, AppError> {
    let changes = Changes {
        title: input.title.as_deref(),
        cover_url: input.cover_url.as_ref().map(Option::as_deref),
        link_url: input.link_url.as_ref().map(Option::as_deref),
        note: input.note.as_ref().map(Option::as_deref),
    };
    let entry = service::entries::update(&state.db, access.list_id, entry_id, changes).await?;
    Ok(Json(entry))
}

pub async fn mark_played(
    State(state): State<AppState>,
    access: ListAccess,
    Path(entry_id): Path<i64>,
) -> Result<Json<Entry>, AppError> {
    let entry = service::entries::set_played(&state.db, access.list_id, entry_id, true).await?;
    Ok(Json(entry))
}

pub async fn unmark_played(
    State(state): State<AppState>,
    access: ListAccess,
    Path(entry_id): Path<i64>,
) -> Result<Json<Entry>, AppError> {
    let entry = service::entries::set_played(&state.db, access.list_id, entry_id, false).await?;
    Ok(Json(entry))
}

pub async fn remove(
    State(state): State<AppState>,
    access: ListAccess,
    Path(entry_id): Path<i64>,
) -> Result<StatusCode, AppError> {
    service::entries::remove(&state.db, access.list_id, entry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn restore(
    State(state): State<AppState>,
    access: ListAccess,
    Path(entry_id): Path<i64>,
) -> Result<Json<Entry>, AppError> {
    let entry = service::entries::restore(&state.db, access.list_id, entry_id).await?;
    Ok(Json(entry))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};
    use sqlx::SqlitePool;

    use crate::test_util::{TestApp, create_list};

    /// A list with one member; returns (token, member id).
    async fn setup(app: &TestApp) -> (String, i64) {
        let token = create_list(app, "Liste").await;
        let (status, member) = app
            .request(
                Method::POST,
                "/api/list/members",
                Some(&token),
                Some(json!({ "name": "Jörg" })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED);
        (token, member["id"].as_i64().unwrap())
    }

    async fn create(app: &TestApp, token: &str, body: Value) -> (StatusCode, Value) {
        app.request(
            Method::POST,
            "/api/list/entries/manual",
            Some(token),
            Some(body),
        )
        .await
    }

    async fn titles(app: &TestApp, token: &str, uri: &str) -> Vec<String> {
        let (status, body) = app.request(Method::GET, uri, Some(token), None).await;
        assert_eq!(status, StatusCode::OK);
        body.as_array()
            .unwrap()
            .iter()
            .map(|e| e["title"].as_str().unwrap().to_owned())
            .collect()
    }

    #[sqlx::test]
    async fn create_manual_entry(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;

        let (status, body) = create(
            &app,
            &token,
            json!({
                "title": "  Minecraft mit Modpack X ",
                "cover_url": "https://example.com/cover.png",
                "note": " ",
                "added_by": member,
            }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["title"], "Minecraft mit Modpack X");
        assert_eq!(body["cover_url"], "https://example.com/cover.png");
        assert_eq!(body["link_url"], Value::Null);
        assert_eq!(body["banner_url"], Value::Null);
        assert_eq!(body["note"], Value::Null);
        assert_eq!(body["provider"], Value::Null);
        assert_eq!(body["added_by"], member);
        assert_eq!(body["played_at"], Value::Null);

        assert_eq!(
            titles(&app, &token, "/api/list/entries").await,
            ["Minecraft mit Modpack X"]
        );
    }

    async fn add_from_provider(
        app: &TestApp,
        token: &str,
        external_id: &str,
        member: i64,
    ) -> (StatusCode, Value) {
        app.request(
            Method::POST,
            "/api/list/entries/provider",
            Some(token),
            Some(json!({ "external_id": external_id, "added_by": member })),
        )
        .await
    }

    #[sqlx::test]
    async fn create_from_provider_takes_provider_data(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;

        let (status, body) = add_from_provider(&app, &token, "892970", member).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["provider"], "steam");
        assert_eq!(body["external_id"], "892970");
        assert_eq!(body["title"], "Valheim");
        assert_eq!(body["cover_url"], "https://example.com/892970.jpg");
        assert_eq!(body["banner_url"], "https://example.com/892970_hero.jpg");
        assert_eq!(body["added_by"], member);
    }

    #[sqlx::test]
    async fn create_from_provider_rejects_duplicates_and_unknowns(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let (_, other_member) = setup(&app).await;

        let (_, entry) = add_from_provider(&app, &token, "892970", member).await;
        let (status, body) = add_from_provider(&app, &token, "892970", member).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "entry_exists");

        // A removed game has to be restored instead.
        let uri = format!("/api/list/entries/{}", entry["id"]);
        app.request(Method::DELETE, &uri, Some(&token), None).await;
        let (status, body) = add_from_provider(&app, &token, "892970", member).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "entry_removed");

        // A manual entry with the same title blocks the provider game.
        create(
            &app,
            &token,
            json!({ "title": "terraria", "added_by": member }),
        )
        .await;
        let (status, body) = add_from_provider(&app, &token, "105600", member).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "entry_title_taken");

        let (status, body) = add_from_provider(&app, &token, "999999", member).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "game_unknown");

        let (status, body) = add_from_provider(&app, &token, "413150", other_member).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "member_unknown");
    }

    #[sqlx::test]
    async fn create_validates_input(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let (_, other_member) = setup(&app).await;

        for (body, code) in [
            (json!({ "title": " ", "added_by": member }), "title_empty"),
            (
                json!({ "title": "x".repeat(201), "added_by": member }),
                "title_too_long",
            ),
            (
                json!({ "title": "A", "link_url": "javascript:alert(1)", "added_by": member }),
                "url_invalid",
            ),
            (
                json!({ "title": "A", "note": "x".repeat(501), "added_by": member }),
                "note_too_long",
            ),
            (
                json!({ "title": "A", "added_by": other_member }),
                "member_unknown",
            ),
        ] {
            let (status, response) = create(&app, &token, body.clone()).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(response["error"], code, "{body}");
        }
    }

    #[sqlx::test]
    async fn titles_are_unique_per_list(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let (other, other_member) = setup(&app).await;

        create(
            &app,
            &token,
            json!({ "title": "Need for Speed™", "added_by": member }),
        )
        .await;

        for title in ["need for speed", "NEED  FOR SPEED®"] {
            let (status, body) =
                create(&app, &token, json!({ "title": title, "added_by": member })).await;
            assert_eq!(status, StatusCode::CONFLICT, "{title}");
            assert_eq!(body["error"], "entry_title_taken");
        }

        let (status, _) = create(
            &app,
            &other,
            json!({ "title": "Need for Speed", "added_by": other_member }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    #[sqlx::test]
    async fn update_sets_and_clears_fields(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let (_, entry) = create(
            &app,
            &token,
            json!({ "title": "Valheim", "link_url": "https://example.com", "added_by": member }),
        )
        .await;
        create(
            &app,
            &token,
            json!({ "title": "Terraria", "added_by": member }),
        )
        .await;
        let uri = format!("/api/list/entries/{}", entry["id"]);

        let (status, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "note": "nur Koop-Kampagne", "link_url": null })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["note"], "nur Koop-Kampagne");
        assert_eq!(body["link_url"], Value::Null);
        assert_eq!(body["title"], "Valheim");

        // Absent fields are kept.
        let (_, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "title": "Valheim (Server)" })),
            )
            .await;
        assert_eq!(body["title"], "Valheim (Server)");
        assert_eq!(body["note"], "nur Koop-Kampagne");

        let (status, body) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "title": "terraria" })),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "entry_title_taken");
    }

    #[sqlx::test]
    async fn provider_entries_only_allow_note_changes(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let (token, _) = setup(&app).await;
        sqlx::query(
            "INSERT INTO entries (list_id, provider, external_id, title, title_key)
             VALUES (1, 'steam', '892970', 'Valheim', 'valheim')",
        )
        .execute(&db)
        .await
        .unwrap();

        let (status, body) = app
            .request(
                Method::PATCH,
                "/api/list/entries/1",
                Some(&token),
                Some(json!({ "title": "Anders" })),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "provider_entry_readonly");

        let (status, body) = app
            .request(
                Method::PATCH,
                "/api/list/entries/1",
                Some(&token),
                Some(json!({ "note": "Server läuft" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["note"], "Server läuft");
    }

    #[sqlx::test]
    async fn played_entries_sort_last_and_keep_their_date(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let mut ids = Vec::new();
        for title in ["A", "B", "C"] {
            let (_, entry) =
                create(&app, &token, json!({ "title": title, "added_by": member })).await;
            ids.push(entry["id"].as_i64().unwrap());
        }
        let played = format!("/api/list/entries/{}/played", ids[0]);

        let (status, first) = app.request(Method::PUT, &played, Some(&token), None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(first["played_at"].is_string());
        assert_eq!(
            titles(&app, &token, "/api/list/entries").await,
            ["B", "C", "A"]
        );

        // Marking again keeps the original date.
        let (_, again) = app.request(Method::PUT, &played, Some(&token), None).await;
        assert_eq!(again["played_at"], first["played_at"]);

        let (status, body) = app
            .request(Method::DELETE, &played, Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["played_at"], Value::Null);
        assert_eq!(
            titles(&app, &token, "/api/list/entries").await,
            ["A", "B", "C"]
        );
    }

    #[sqlx::test]
    async fn remove_and_restore(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, member) = setup(&app).await;
        let (_, entry) = create(
            &app,
            &token,
            json!({ "title": "Valheim", "added_by": member }),
        )
        .await;
        let uri = format!("/api/list/entries/{}", entry["id"]);

        let (status, _) = app.request(Method::DELETE, &uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert!(titles(&app, &token, "/api/list/entries").await.is_empty());
        assert_eq!(
            titles(&app, &token, "/api/list/entries/removed").await,
            ["Valheim"]
        );

        // Removed entries cannot be changed, and still hold their title.
        let (status, _) = app
            .request(
                Method::PATCH,
                &uri,
                Some(&token),
                Some(json!({ "note": "x" })),
            )
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = app
            .request(Method::PUT, &format!("{uri}/played"), Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = create(
            &app,
            &token,
            json!({ "title": "valheim", "added_by": member }),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);

        let (status, body) = app
            .request(Method::POST, &format!("{uri}/restore"), Some(&token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["removed_at"], Value::Null);
        assert_eq!(titles(&app, &token, "/api/list/entries").await, ["Valheim"]);
    }

    #[sqlx::test]
    async fn entries_of_other_lists_are_not_found(db: SqlitePool) {
        let app = TestApp::new(db);
        let (token, _) = setup(&app).await;
        let (other, other_member) = setup(&app).await;
        let (_, entry) = create(
            &app,
            &other,
            json!({ "title": "Valheim", "added_by": other_member }),
        )
        .await;
        let uri = format!("/api/list/entries/{}", entry["id"]);

        for (method, uri) in [
            (Method::PATCH, uri.clone()),
            (Method::DELETE, uri.clone()),
            (Method::PUT, format!("{uri}/played")),
            (Method::POST, format!("{uri}/restore")),
        ] {
            let body = (method == Method::PATCH).then(|| json!({ "note": "x" }));
            let (status, _) = app.request(method.clone(), &uri, Some(&token), body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
        }
    }
}
