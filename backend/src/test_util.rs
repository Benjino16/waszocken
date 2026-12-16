use std::{net::SocketAddr, sync::Arc};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::SqlitePool;
use tower::ServiceExt;

use crate::{
    app::{self, AppState},
    provider::mock::MockProvider,
    worker::{price_queue::PriceQueue, prices::PriceWorker},
};

/// Sends requests straight to the router, without a TCP server. Uses the
/// mock provider with its sample games; the price worker only runs when a
/// test calls `run_price_worker`.
pub struct TestApp {
    router: Router,
    pub provider: Arc<MockProvider>,
    pub worker: PriceWorker,
}

impl TestApp {
    pub fn new(db: SqlitePool) -> Self {
        let provider = Arc::new(MockProvider::with_sample_games());
        let price_queue = PriceQueue::default();
        let worker = PriceWorker::new(db.clone(), provider.clone(), price_queue.clone());
        let state = AppState {
            db,
            provider: provider.clone(),
            price_queue,
        };
        Self {
            router: app::router(state, None),
            provider,
            worker,
        }
    }

    /// Processes everything queued so far; returns how many prices were stored.
    pub async fn run_price_worker(&self) -> usize {
        let mut stored = 0;
        loop {
            match self.worker.run_once().await {
                Ok(0) => return stored,
                Ok(count) => stored += count,
                Err(err) => panic!("price worker failed: {err}"),
            }
        }
    }

    pub async fn raw(
        &self,
        method: Method,
        uri: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> Response {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let body = match body {
            Some(body) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(body.to_string())
            }
            None => Body::empty(),
        };
        let mut request = request.body(body).unwrap();
        // Normally provided by `into_make_service_with_connect_info`.
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 12345))));

        self.router.clone().oneshot(request).await.unwrap()
    }

    /// Sends a request and parses the response body as JSON (`Null` if empty).
    pub async fn request(
        &self,
        method: Method,
        uri: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let response = self.raw(method, uri, token, body).await;
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
        };
        (status, body)
    }
}

/// Creates a list and returns its token.
/// Creates a list in region DE, which the price fixtures (EUR) assume.
pub async fn create_list(app: &TestApp, name: &str) -> String {
    let (status, body) = app
        .request(
            Method::POST,
            "/api/lists",
            None,
            Some(serde_json::json!({ "name": name, "region": "DE" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["token"].as_str().unwrap().to_owned()
}
