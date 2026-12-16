use std::{collections::HashMap, sync::Arc, time::Duration};

use sqlx::SqlitePool;

use crate::{
    domain::price::Price,
    provider::{GameProvider, ProviderError},
    repo,
    worker::price_queue::PriceQueue,
};

/// Games per provider request.
const BATCH_SIZE: usize = 50;
const MIN_BACKOFF: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(10 * 60);

/// Fetches queued prices and stores them (UC-15). Throttling to the
/// provider's limits is the provider's job; the worker only backs off when a
/// request fails.
pub struct PriceWorker {
    db: SqlitePool,
    provider: Arc<dyn GameProvider>,
    queue: PriceQueue,
}

impl PriceWorker {
    pub fn new(db: SqlitePool, provider: Arc<dyn GameProvider>, queue: PriceQueue) -> Self {
        Self {
            db,
            provider,
            queue,
        }
    }

    pub async fn run(self) {
        let mut backoff = MIN_BACKOFF;
        loop {
            if self.queue.is_empty() {
                self.queue.wait().await;
            }
            match self.run_once().await {
                Ok(_) => backoff = MIN_BACKOFF,
                Err(err) => {
                    let delay = match &err {
                        ProviderError::RateLimited {
                            retry_after: Some(retry_after),
                        } => (*retry_after).max(backoff),
                        _ => backoff,
                    };
                    tracing::warn!("price fetch failed, retrying in {delay:?}: {err}");
                    tokio::time::sleep(delay).await;
                    backoff = (backoff * 2).min(MAX_BACKOFF);
                }
            }
        }
    }

    /// Fetches and stores one batch; returns how many prices were stored.
    ///
    /// Failed keys are dropped rather than re-queued: they are still missing
    /// or stale in the database, so the next list access enqueues them again.
    /// Keys the provider left out of a successful answer wait a while first.
    pub async fn run_once(&self) -> Result<usize, ProviderError> {
        let Some((region, external_ids)) = self.queue.take_batch(BATCH_SIZE) else {
            return Ok(0);
        };
        // The provider is never called inside a transaction (NF-3).
        let prices = match self.provider.prices(&external_ids, &region).await {
            Ok(prices) => prices,
            Err(err) => {
                self.queue.finish(&region, &external_ids);
                return Err(err);
            }
        };
        if let Err(err) = self.store(&region, &prices).await {
            tracing::error!("storing prices failed: {err:#}");
        }
        // Not answered although the request worked: their price stays
        // missing or stale, so without a delay every poll would ask again.
        let unanswered: Vec<String> = external_ids
            .iter()
            .filter(|id| !prices.contains_key(*id))
            .cloned()
            .collect();
        if !unanswered.is_empty() {
            tracing::warn!(
                "no price for {} games in {region}, retrying later: {unanswered:?}",
                unanswered.len()
            );
            self.queue.retry_later(&region, &unanswered);
        }
        // Only now, so a poll in between does not enqueue them again.
        self.queue.finish(&region, &external_ids);
        Ok(prices.len())
    }

    async fn store(&self, region: &str, prices: &HashMap<String, Price>) -> sqlx::Result<()> {
        let now = chrono::Utc::now().timestamp();
        let mut tx = self.db.begin().await?;
        for (external_id, price) in prices {
            repo::prices::upsert(
                &mut *tx,
                self.provider.id(),
                external_id,
                region,
                price,
                now,
            )
            .await?;
        }
        tx.commit().await
    }
}

#[cfg(test)]
mod tests {
    use axum::http::Method;
    use serde_json::{Value, json};
    use sqlx::SqlitePool;

    use crate::{
        domain::price::Price,
        provider::mock::{Failure, eur},
        test_util::{TestApp, create_list},
    };

    /// A list with one member and the given provider games; returns the token.
    async fn setup(app: &TestApp, external_ids: &[&str]) -> String {
        let token = create_list(app, "Liste").await;
        let (_, member) = app
            .request(
                Method::POST,
                "/api/list/members",
                Some(&token),
                Some(json!({ "name": "Jörg" })),
            )
            .await;
        for external_id in external_ids {
            app.request(
                Method::POST,
                "/api/list/entries/provider",
                Some(&token),
                Some(json!({ "external_id": external_id, "added_by": member["id"] })),
            )
            .await;
        }
        token
    }

    async fn prices(app: &TestApp, token: &str) -> Vec<Value> {
        let (_, body) = app
            .request(Method::GET, "/api/list/entries", Some(token), None)
            .await;
        body.as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["price"].clone())
            .collect()
    }

    #[sqlx::test]
    async fn viewing_a_list_fetches_missing_prices(db: SqlitePool) {
        let app = TestApp::new(db);
        // Valheim costs 19.99 €, Hogwarts Legacy has no price, Apex is free.
        let token = setup(&app, &["892970", "990080", "1172470"]).await;

        assert_eq!(
            prices(&app, &token).await,
            vec![json!({ "status": "loading" }); 3]
        );
        assert_eq!(app.run_price_worker().await, 3);

        let prices = prices(&app, &token).await;
        assert!(prices.contains(&json!({
            "status": "available",
            "currency": "EUR",
            "final_cents": 1999,
            "initial_cents": 1999,
            "discount_percent": 0,
        })));
        assert!(prices.contains(&json!({ "status": "unavailable" })));
        assert!(prices.contains(&json!({ "status": "free" })));
    }

    #[sqlx::test]
    async fn polling_does_not_duplicate_requests(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = setup(&app, &["892970", "105600"]).await;

        for _ in 0..3 {
            prices(&app, &token).await;
        }
        app.run_price_worker().await;
        // Fresh prices are not fetched again.
        prices(&app, &token).await;
        assert_eq!(app.run_price_worker().await, 0);

        let requests = app.provider.price_requests();
        assert_eq!(requests.len(), 1, "{requests:?}");
        assert_eq!(requests[0].1.len(), 2);
    }

    #[sqlx::test]
    async fn stale_prices_are_shown_until_refreshed(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let token = setup(&app, &["892970"]).await;
        prices(&app, &token).await;
        app.run_price_worker().await;

        app.provider.set_price("892970", Price::Available(eur(999)));
        sqlx::query("UPDATE game_prices SET fetched_at = unixepoch() - 2 * 3600")
            .execute(&db)
            .await
            .unwrap();

        // The old price stays visible while the new one is fetched.
        assert_eq!(prices(&app, &token).await[0]["final_cents"], 1999);
        assert_eq!(app.run_price_worker().await, 1);
        assert_eq!(prices(&app, &token).await[0]["final_cents"], 999);
    }

    #[sqlx::test]
    async fn region_change_fetches_prices_for_the_new_region(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = setup(&app, &["892970"]).await;
        prices(&app, &token).await;
        app.run_price_worker().await;

        app.request(
            Method::PATCH,
            "/api/list",
            Some(&token),
            Some(json!({ "region": "US" })),
        )
        .await;
        assert_eq!(
            prices(&app, &token).await[0],
            json!({ "status": "loading" })
        );
        app.run_price_worker().await;

        let requests = app.provider.price_requests();
        assert_eq!(requests.last().unwrap().0, "US");
        assert_eq!(prices(&app, &token).await[0]["status"], "available");
    }

    #[sqlx::test]
    async fn failed_fetches_are_retried_on_the_next_view(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = setup(&app, &["892970"]).await;

        app.provider.set_failure(Some(Failure::RateLimited));
        prices(&app, &token).await;
        assert!(app.worker.run_once().await.is_err());
        // Dropped from the queue, nothing left to do until the list is viewed.
        assert_eq!(app.worker.run_once().await.unwrap(), 0);

        app.provider.set_failure(None);
        assert_eq!(prices(&app, &token).await[0]["status"], "loading");
        assert_eq!(app.run_price_worker().await, 1);
        assert_eq!(prices(&app, &token).await[0]["status"], "available");
    }

    #[sqlx::test]
    async fn unanswered_prices_are_not_fetched_on_every_poll(db: SqlitePool) {
        let app = TestApp::new(db.clone());
        let token = setup(&app, &["892970"]).await;
        // A game the provider leaves out of its price answer.
        sqlx::query(
            "INSERT INTO entries (list_id, provider, external_id, title, title_key)
             SELECT id, 'steam', '999', 'Unknown', 'unknown' FROM lists",
        )
        .execute(&db)
        .await
        .unwrap();

        prices(&app, &token).await;
        assert_eq!(app.run_price_worker().await, 1);
        // Still loading, so the frontend keeps polling.
        for _ in 0..3 {
            assert!(
                prices(&app, &token)
                    .await
                    .contains(&json!({ "status": "loading" }))
            );
            assert_eq!(app.run_price_worker().await, 0);
        }

        let requests = app.provider.price_requests();
        assert_eq!(requests.len(), 1, "{requests:?}");
    }

    #[sqlx::test]
    async fn manual_entries_are_never_fetched(db: SqlitePool) {
        let app = TestApp::new(db);
        let token = setup(&app, &[]).await;
        app.request(
            Method::POST,
            "/api/list/entries/manual",
            Some(&token),
            Some(json!({ "title": "Minecraft", "added_by": 1 })),
        )
        .await;

        assert_eq!(prices(&app, &token).await, [Value::Null]);
        assert_eq!(app.run_price_worker().await, 0);
        assert!(app.provider.price_requests().is_empty());
    }
}
