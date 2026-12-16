use std::{net::IpAddr, net::SocketAddr, time::Duration};

use axum::{
    Json,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderName, Request, StatusCode},
    response::{IntoResponse, Response},
};
use governor::middleware::NoOpMiddleware;
use serde_json::json;
use tower_governor::{
    GovernorError,
    governor::{GovernorConfig, GovernorConfigBuilder},
    key_extractor::KeyExtractor,
};

pub use tower_governor::GovernorLayer;

pub type RateLimitLayer = GovernorLayer<ClientIp, NoOpMiddleware, Body>;

/// Rate limits per client IP (NF-1).
///
/// Token lookups are generous enough for polling from a few tabs; list
/// creation allows a small burst and then one list per minute.
pub fn token_lookup(ip: ClientIp) -> RateLimitLayer {
    layer(
        GovernorConfigBuilder::default()
            .per_millisecond(200)
            .burst_size(50)
            .key_extractor(ip)
            .finish()
            .expect("valid rate limit config"),
    )
}

pub fn create_list(ip: ClientIp) -> RateLimitLayer {
    layer(
        GovernorConfigBuilder::default()
            .per_second(60)
            .burst_size(5)
            .key_extractor(ip)
            .finish()
            .expect("valid rate limit config"),
    )
}

fn layer(config: GovernorConfig<ClientIp, NoOpMiddleware>) -> RateLimitLayer {
    // Drop state for clients that have not been seen for a while.
    let limiter = config.limiter().clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        loop {
            interval.tick().await;
            limiter.retain_recent();
        }
    });

    GovernorLayer::new(config).error_handler(error_response)
}

fn error_response(err: GovernorError) -> Response {
    match err {
        GovernorError::TooManyRequests { headers, .. } => {
            let mut response = (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({ "error": "too_many_requests" })),
            )
                .into_response();
            if let Some(headers) = headers {
                response.headers_mut().extend(headers);
            }
            response
        }
        GovernorError::UnableToExtractKey => {
            tracing::error!("rate limiter could not determine client IP");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "internal" })),
            )
                .into_response()
        }
        GovernorError::Other { code, msg, .. } => (
            code,
            Json(json!({ "error": msg.unwrap_or_else(|| "error".to_owned()) })),
        )
            .into_response(),
    }
}

/// Identifies clients by the configured proxy header, or by the peer address.
#[derive(Clone)]
pub struct ClientIp {
    header: Option<HeaderName>,
}

impl ClientIp {
    pub fn new(header: Option<HeaderName>) -> Self {
        Self { header }
    }
}

impl KeyExtractor for ClientIp {
    type Key = IpAddr;

    fn extract<T>(&self, req: &Request<T>) -> Result<IpAddr, GovernorError> {
        let ip = match &self.header {
            Some(header) => req
                .headers()
                .get(header)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse().ok()),
            None => req
                .extensions()
                .get::<ConnectInfo<SocketAddr>>()
                .map(|ConnectInfo(addr)| addr.ip()),
        };
        ip.ok_or(GovernorError::UnableToExtractKey)
    }
}
