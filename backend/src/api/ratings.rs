use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::{api::auth::ListAccess, app::AppState, error::AppError, service};

#[derive(Debug, Deserialize)]
pub struct VoteInput {
    /// -1, 1 or 2.
    pub value: i64,
}

pub async fn vote(
    State(state): State<AppState>,
    access: ListAccess,
    Path((entry_id, member_id)): Path<(i64, i64)>,
    Json(input): Json<VoteInput>,
) -> Result<StatusCode, AppError> {
    service::ratings::vote(&state.db, access.list_id, entry_id, member_id, input.value).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unvote(
    State(state): State<AppState>,
    access: ListAccess,
    Path((entry_id, member_id)): Path<(i64, i64)>,
) -> Result<StatusCode, AppError> {
    service::ratings::unvote(&state.db, access.list_id, entry_id, member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn own(
    State(state): State<AppState>,
    access: ListAccess,
    Path((entry_id, member_id)): Path<(i64, i64)>,
) -> Result<StatusCode, AppError> {
    service::ratings::set_owned(&state.db, access.list_id, entry_id, member_id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn disown(
    State(state): State<AppState>,
    access: ListAccess,
    Path((entry_id, member_id)): Path<(i64, i64)>,
) -> Result<StatusCode, AppError> {
    service::ratings::set_owned(&state.db, access.list_id, entry_id, member_id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::{Value, json};
    use sqlx::SqlitePool;

    use crate::test_util::{TestApp, create_list};

    struct Setup {
        token: String,
        members: Vec<i64>,
    }

    /// A list with three members.
    async fn setup(app: &TestApp) -> Setup {
        let token = create_list(app, "Liste").await;
        let mut members = Vec::new();
        for name in ["Anna", "Ben", "Cem"] {
            let (_, member) = app
                .request(
                    Method::POST,
                    "/api/list/members",
                    Some(&token),
                    Some(json!({ "name": name })),
                )
                .await;
            members.push(member["id"].as_i64().unwrap());
        }
        Setup { token, members }
    }

    async fn add_manual(app: &TestApp, s: &Setup, title: &str) -> i64 {
        let (status, entry) = app
            .request(
                Method::POST,
                "/api/list/entries/manual",
                Some(&s.token),
                Some(json!({ "title": title, "added_by": s.members[0] })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED);
        entry["id"].as_i64().unwrap()
    }

    /// Inserts a provider entry and optionally its cached price (EUR, DE).
    async fn add_provider(db: &SqlitePool, title: &str, price_cents: Option<i64>) -> i64 {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO entries (list_id, provider, external_id, title, title_key)
             VALUES (1, 'steam', ?1, ?1, lower(?1)) RETURNING id",
        )
        .bind(title)
        .fetch_one(db)
        .await
        .unwrap();
        if let Some(cents) = price_cents {
            sqlx::query(
                "INSERT INTO game_prices
                   (provider, external_id, region, currency, final_cents, initial_cents, discount_percent)
                 VALUES ('steam', ?, 'DE', 'EUR', ?, ?, 0)",
            )
            .bind(title)
            .bind(cents)
            .bind(cents)
            .execute(db)
            .await
            .unwrap();
        }
        id
    }

    async fn vote(app: &TestApp, s: &Setup, entry: i64, member: i64, value: i64) -> StatusCode {
        let uri = format!("/api/list/entries/{entry}/votes/{member}");
        let (status, _) = app
            .request(
                Method::PUT,
                &uri,
                Some(&s.token),
                Some(json!({ "value": value })),
            )
            .await;
        status
    }

    async fn own(app: &TestApp, s: &Setup, entry: i64, member: i64) -> StatusCode {
        let uri = format!("/api/list/entries/{entry}/owners/{member}");
        app.request(Method::PUT, &uri, Some(&s.token), None).await.0
    }

    async fn entries(app: &TestApp, s: &Setup) -> Vec<Value> {
        let (status, body) = app
            .request(Method::GET, "/api/list/entries", Some(&s.token), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        body.as_array().unwrap().clone()
    }

    fn titles(entries: &[Value]) -> Vec<&str> {
        entries
            .iter()
            .map(|e| e["title"].as_str().unwrap())
            .collect()
    }

    #[sqlx::test]
    async fn votes_and_owners_make_up_the_score(db: SqlitePool) {
        let app = TestApp::new(db);
        let s = setup(&app).await;
        let entry = add_manual(&app, &s, "Valheim").await;
        let [anna, ben, cem] = s.members[..] else {
            unreachable!()
        };

        assert_eq!(vote(&app, &s, entry, anna, 2).await, StatusCode::NO_CONTENT);
        assert_eq!(vote(&app, &s, entry, ben, 1).await, StatusCode::NO_CONTENT);
        // A new vote overwrites the old one.
        assert_eq!(vote(&app, &s, entry, ben, -1).await, StatusCode::NO_CONTENT);
        assert_eq!(own(&app, &s, entry, cem).await, StatusCode::NO_CONTENT);
        // Owning twice is a no-op.
        assert_eq!(own(&app, &s, entry, cem).await, StatusCode::NO_CONTENT);

        let list = entries(&app, &s).await;
        assert_eq!(list[0]["score"], 2);
        assert_eq!(
            list[0]["votes"],
            json!([{ "member_id": anna, "value": 2 }, { "member_id": ben, "value": -1 }])
        );
        assert_eq!(list[0]["owners"], json!([cem]));

        // Back to neutral, and not owning anymore.
        let uri = format!("/api/list/entries/{entry}/votes/{anna}");
        let (status, _) = app
            .request(Method::DELETE, &uri, Some(&s.token), None)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let uri = format!("/api/list/entries/{entry}/owners/{cem}");
        let (status, _) = app
            .request(Method::DELETE, &uri, Some(&s.token), None)
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);

        let list = entries(&app, &s).await;
        assert_eq!(list[0]["score"], -1);
        assert_eq!(list[0]["owners"], json!([]));
    }

    #[sqlx::test]
    async fn invalid_votes_are_rejected(db: SqlitePool) {
        let app = TestApp::new(db);
        let s = setup(&app).await;
        let entry = add_manual(&app, &s, "Valheim").await;

        for value in [0, 3, -2] {
            assert_eq!(
                vote(&app, &s, entry, s.members[0], value).await,
                StatusCode::BAD_REQUEST
            );
        }
        assert_eq!(vote(&app, &s, entry, 999, 1).await, StatusCode::BAD_REQUEST);
        assert_eq!(
            vote(&app, &s, 999, s.members[0], 1).await,
            StatusCode::NOT_FOUND
        );
    }

    #[sqlx::test]
    async fn votes_are_frozen_on_played_entries_but_ownership_is_not(db: SqlitePool) {
        let app = TestApp::new(db);
        let s = setup(&app).await;
        let entry = add_manual(&app, &s, "Valheim").await;
        let member = s.members[0];
        vote(&app, &s, entry, member, 1).await;

        let played = format!("/api/list/entries/{entry}/played");
        app.request(Method::PUT, &played, Some(&s.token), None)
            .await;

        assert_eq!(vote(&app, &s, entry, member, 2).await, StatusCode::CONFLICT);
        let uri = format!("/api/list/entries/{entry}/votes/{member}");
        let (status, body) = app
            .request(Method::DELETE, &uri, Some(&s.token), None)
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "entry_played");

        assert_eq!(own(&app, &s, entry, member).await, StatusCode::NO_CONTENT);

        // Votes stay visible while frozen and are editable again afterwards.
        let list = entries(&app, &s).await;
        assert_eq!(list[0]["votes"][0]["value"], 1);
        app.request(Method::DELETE, &played, Some(&s.token), None)
            .await;
        assert_eq!(
            vote(&app, &s, entry, member, 2).await,
            StatusCode::NO_CONTENT
        );
    }

    #[sqlx::test]
    async fn price_states_are_reported(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let s = setup(&app).await;
        add_manual(&app, &s, "Manuell").await;
        add_provider(&db, "Mit Preis", Some(1999)).await;
        add_provider(&db, "Ohne Preis", None).await;
        let unavailable = add_provider(&db, "Nicht erhältlich", None).await;
        sqlx::query(
            "INSERT INTO game_prices (provider, external_id, region)
             SELECT provider, external_id, 'DE' FROM entries WHERE id = ?",
        )
        .bind(unavailable)
        .execute(&db)
        .await
        .unwrap();

        let list = entries(&app, &s).await;
        let price_of =
            |title: &str| list.iter().find(|e| e["title"] == title).unwrap()["price"].clone();
        assert_eq!(price_of("Manuell"), Value::Null);
        assert_eq!(price_of("Ohne Preis"), json!({ "status": "loading" }));
        assert_eq!(
            price_of("Nicht erhältlich"),
            json!({ "status": "unavailable" })
        );
        assert_eq!(
            price_of("Mit Preis"),
            json!({
                "status": "available",
                "currency": "EUR",
                "final_cents": 1999,
                "initial_cents": 1999,
                "discount_percent": 0,
            })
        );
    }

    #[sqlx::test]
    async fn entries_are_sorted_by_score_then_group_price(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let s = setup(&app).await;
        let [anna, ben, _] = s.members[..] else {
            unreachable!()
        };

        let manual = add_manual(&app, &s, "Manuell").await;
        // Group price with 3 members: 4 € × 3 = 12 €.
        let cheap = add_provider(&db, "Günstig", Some(400)).await;
        // 10 € × 1 non-owner = 10 €; its two owners also add +2 to the score.
        let owned = add_provider(&db, "Besessen", Some(1000)).await;
        let liked = add_provider(&db, "Beliebt", Some(5000)).await;

        vote(&app, &s, liked, anna, 2).await;
        vote(&app, &s, liked, ben, 1).await;
        own(&app, &s, owned, anna).await;
        own(&app, &s, owned, ben).await;
        vote(&app, &s, cheap, anna, 2).await;
        vote(&app, &s, manual, anna, 2).await;

        // Beliebt 3, then a tie at 2: Besessen (10 €) < Günstig (12 €) < Manuell (no price).
        assert_eq!(
            titles(&entries(&app, &s).await),
            ["Beliebt", "Besessen", "Günstig", "Manuell"]
        );
    }
}
