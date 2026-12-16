//! Steam Store provider (NF-3).
//!
//! - Search: `IStoreQueryService/SearchSuggestions`, filtered to games.
//! - Details: `IStoreBrowseService/GetItems` with assets, one app per request.
//! - Prices: `appdetails?filters=price_overview` for many apps at once, plus
//!   `IStoreBrowseService/GetItems` for apps without a price (free or not
//!   purchasable).
//!
//! All requests share one throttle of about 200 per 5 minutes. On 429, 403 or
//! a `null` body, Steam is left alone for a cooldown.

mod api;
mod cache;

use std::{
    collections::HashMap,
    num::NonZeroU32,
    sync::Mutex,
    time::{Duration, Instant},
};

use anyhow::Context;
use async_trait::async_trait;
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use reqwest::{StatusCode, header::RETRY_AFTER};
use serde_json::json;

use crate::{
    domain::price::Price,
    provider::{GameDetails, GameProvider, GameSummary, ProviderError},
};

const STORE_API: &str = "https://store.steampowered.com/api";
const WEB_API: &str = "https://api.steampowered.com";
/// Language of titles and search matching.
const LANGUAGE: &str = "english";

/// 200 requests per 5 minutes, with a little room for bursts.
const REQUEST_INTERVAL: Duration = Duration::from_millis(1500);
const REQUEST_BURST: u32 = 10;
/// How long a user-facing request (search, add) waits for the throttle.
const INTERACTIVE_MAX_WAIT: Duration = Duration::from_secs(3);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_COOLDOWN: Duration = Duration::from_secs(60);

const SEARCH_RESULTS: u32 = 10;
const SEARCH_CACHE_TTL: Duration = Duration::from_secs(60 * 60);
const SEARCH_CACHE_SIZE: usize = 1000;

pub struct SteamProvider {
    http: reqwest::Client,
    throttle: DefaultDirectRateLimiter,
    cooldown_until: Mutex<Option<Instant>>,
    /// Keyed by region and lowercased query (UC-10).
    search_cache: cache::TtlCache<(String, String), Vec<GameSummary>>,
}

impl SteamProvider {
    pub fn new() -> anyhow::Result<Self> {
        // Bundled roots, so the binary needs no CA store on the host (NF-8).
        let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .map(|cert| reqwest::Certificate::from_der(cert))
            .collect::<Result<Vec<_>, _>>()
            .context("invalid root certificate")?;
        let http = reqwest::Client::builder()
            .tls_certs_only(roots)
            .timeout(REQUEST_TIMEOUT)
            .user_agent(concat!("waszocken/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("building HTTP client")?;
        let quota = Quota::with_period(REQUEST_INTERVAL)
            .expect("non-zero interval")
            .allow_burst(NonZeroU32::new(REQUEST_BURST).expect("non-zero burst"));

        Ok(Self {
            http,
            throttle: RateLimiter::direct(quota),
            cooldown_until: Mutex::new(None),
            search_cache: cache::TtlCache::new(SEARCH_CACHE_TTL, SEARCH_CACHE_SIZE),
        })
    }

    /// Sends a throttled GET and returns the body. `max_wait` bounds the wait
    /// for the throttle; background work passes `None` and waits as long as
    /// needed.
    async fn get(
        &self,
        url: &str,
        query: &[(&str, &str)],
        max_wait: Option<Duration>,
    ) -> Result<String, ProviderError> {
        self.check_cooldown()?;
        match max_wait {
            Some(max_wait) => tokio::time::timeout(max_wait, self.throttle.until_ready())
                .await
                .map_err(|_| ProviderError::RateLimited { retry_after: None })?,
            None => self.throttle.until_ready().await,
        }

        let response = self
            .http
            .get(url)
            .query(query)
            .send()
            .await
            .map_err(|err| ProviderError::Unavailable(err.into()))?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::FORBIDDEN {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .map(Duration::from_secs);
            return Err(self.start_cooldown(retry_after));
        }
        if !status.is_success() {
            return Err(ProviderError::Unavailable(anyhow::anyhow!(
                "Steam responded with {status}"
            )));
        }
        let body = response
            .text()
            .await
            .map_err(|err| ProviderError::Unavailable(err.into()))?;
        // appdetails answers `null` instead of 429 when it is overloaded.
        if body.trim() == "null" {
            return Err(self.start_cooldown(None));
        }
        Ok(body)
    }

    fn check_cooldown(&self) -> Result<(), ProviderError> {
        let mut cooldown_until = self.cooldown_until.lock().unwrap();
        match *cooldown_until {
            Some(until) if until > Instant::now() => Err(ProviderError::RateLimited {
                retry_after: Some(until - Instant::now()),
            }),
            Some(_) => {
                *cooldown_until = None;
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn start_cooldown(&self, retry_after: Option<Duration>) -> ProviderError {
        let duration = retry_after.unwrap_or(DEFAULT_COOLDOWN);
        tracing::warn!("Steam is rate limiting us, pausing for {duration:?}");
        *self.cooldown_until.lock().unwrap() = Some(Instant::now() + duration);
        ProviderError::RateLimited {
            retry_after: Some(duration),
        }
    }

    /// Asks Steam which of the apps are free to play.
    async fn free_flags(
        &self,
        app_ids: &[&str],
        region: &str,
    ) -> Result<HashMap<String, bool>, ProviderError> {
        let ids: Vec<_> = app_ids
            .iter()
            .filter_map(|id| id.parse::<u64>().ok())
            .map(|appid| json!({ "appid": appid }))
            .collect();
        let input = json!({
            "ids": ids,
            "context": { "language": LANGUAGE, "country_code": region, "steam_realm": 1 },
            "data_request": {},
        })
        .to_string();
        let body = self
            .get(
                &format!("{WEB_API}/IStoreBrowseService/GetItems/v1/"),
                &[("input_json", &input)],
                None,
            )
            .await?;
        api::parse_free(&body).map_err(ProviderError::Unavailable)
    }
}

#[async_trait]
impl GameProvider for SteamProvider {
    fn id(&self) -> &'static str {
        "steam"
    }

    async fn search(&self, query: &str, region: &str) -> Result<Vec<GameSummary>, ProviderError> {
        let key = (region.to_owned(), query.to_lowercase());
        if let Some(results) = self.search_cache.get(&key) {
            return Ok(results);
        }

        let input = json!({
            "search_term": query,
            "max_results": SEARCH_RESULTS,
            "context": { "language": LANGUAGE, "country_code": region, "steam_realm": 1 },
            "data_request": { "include_assets": true },
            "filters": { "type_filters": { "include_games": true } },
        })
        .to_string();
        let body = self
            .get(
                &format!("{WEB_API}/IStoreQueryService/SearchSuggestions/v1/"),
                &[("input_json", &input)],
                Some(INTERACTIVE_MAX_WAIT),
            )
            .await?;
        let results = api::parse_search(&body).map_err(ProviderError::Unavailable)?;

        self.search_cache.insert(key, results.clone());
        Ok(results)
    }

    async fn details(
        &self,
        external_id: &str,
        region: &str,
    ) -> Result<Option<GameDetails>, ProviderError> {
        if !api::is_app_id(external_id) {
            return Ok(None);
        }
        let Ok(app_id) = external_id.parse::<u64>() else {
            return Ok(None);
        };
        let input = json!({
            "ids": [{ "appid": app_id }],
            "context": { "language": LANGUAGE, "country_code": region, "steam_realm": 1 },
            "data_request": { "include_assets": true },
        })
        .to_string();
        let body = self
            .get(
                &format!("{WEB_API}/IStoreBrowseService/GetItems/v1/"),
                &[("input_json", &input)],
                Some(INTERACTIVE_MAX_WAIT),
            )
            .await?;
        api::parse_details(&body, external_id).map_err(ProviderError::Unavailable)
    }

    async fn prices(
        &self,
        external_ids: &[String],
        region: &str,
    ) -> Result<HashMap<String, Price>, ProviderError> {
        let app_ids: Vec<&str> = external_ids
            .iter()
            .map(String::as_str)
            .filter(|id| api::is_app_id(id))
            .collect();
        if app_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let body = self
            .get(
                &format!("{STORE_API}/appdetails"),
                &[
                    ("appids", &app_ids.join(",")),
                    ("cc", region),
                    ("filters", "price_overview"),
                ],
                None,
            )
            .await?;
        let parsed = api::parse_prices(&body).map_err(ProviderError::Unavailable)?;

        let mut prices = HashMap::new();
        let mut without_price = Vec::new();
        for app_id in &app_ids {
            match parsed.get(*app_id) {
                Some(Some(price)) => {
                    prices.insert(app_id.to_string(), price.clone());
                }
                Some(None) => without_price.push(*app_id),
                // Not in the response: retried on a later list view.
                None => {}
            }
        }

        if !without_price.is_empty() {
            // If this fails, the prices found so far are still worth storing.
            match self.free_flags(&without_price, region).await {
                Ok(free) => {
                    for app_id in without_price {
                        if let Some(&is_free) = free.get(app_id) {
                            let price = if is_free {
                                Price::Free
                            } else {
                                Price::Unavailable
                            };
                            prices.insert(app_id.to_owned(), price);
                        }
                    }
                }
                Err(err) => tracing::warn!("checking free games failed: {err}"),
            }
        }
        Ok(prices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Talks to the real Steam API: `cargo test steam_live -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn steam_live() {
        let steam = SteamProvider::new().unwrap();

        let results = steam.search("valheim", "DE").await.unwrap();
        assert!(results.iter().any(|game| game.external_id == "892970"));
        assert!(
            results
                .iter()
                .all(|game| !game.title.contains("Soundtrack"))
        );

        let details = steam.details("892970", "DE").await.unwrap().unwrap();
        assert_eq!(details.title, "Valheim");
        assert!(details.banner_url.unwrap().contains("library_hero"));
        assert_eq!(steam.details("1620250", "DE").await.unwrap(), None);

        let ids = ["892970", "1172470"].map(String::from);
        let prices = steam.prices(&ids, "DE").await.unwrap();
        assert!(
            matches!(prices["892970"], Price::Available(ref amount) if amount.currency == "EUR")
        );
        assert_eq!(prices["1172470"], Price::Free);
    }
}
