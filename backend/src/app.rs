use axum::{
    Router,
    http::{HeaderName, HeaderValue, header::REFERRER_POLICY},
};
use std::sync::Arc;

use sqlx::SqlitePool;
use tower_http::{set_header::SetResponseHeaderLayer, trace::TraceLayer};

use crate::{
    api::{self, rate_limit::ClientIp},
    provider::GameProvider,
    web,
    worker::price_queue::PriceQueue,
};

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub provider: Arc<dyn GameProvider>,
    pub price_queue: PriceQueue,
}

pub fn router(state: AppState, client_ip_header: Option<HeaderName>) -> Router {
    Router::new()
        .nest("/api", api::router(ClientIp::new(client_ip_header)))
        .fallback(web::fallback)
        // Invite links carry the token, so never leak the URL to other sites (NF-1).
        .layer(SetResponseHeaderLayer::overriding(
            REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
