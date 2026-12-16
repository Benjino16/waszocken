//! Game providers (NF-2). Services only see the `GameProvider` trait and the
//! neutral types below; provider-specific fields stay in the implementation.

use std::{collections::HashMap, time::Duration};

use async_trait::async_trait;

use crate::{domain::price::Price, error::AppError};

pub mod mock;
pub mod steam;

/// A search hit (UC-10).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct GameSummary {
    pub external_id: String,
    pub title: String,
    pub cover_url: Option<String>,
}

/// What is stored when a game is added to a list (UC-11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameDetails {
    pub external_id: String,
    pub title: String,
    /// Small image with title, e.g. for lists and search results.
    pub cover_url: Option<String>,
    /// Wide background without title, e.g. behind a game's card.
    pub banner_url: Option<String>,
    pub link_url: Option<String>,
}

#[derive(Debug)]
pub enum ProviderError {
    /// The provider asked us to slow down (e.g. HTTP 429).
    RateLimited { retry_after: Option<Duration> },
    /// Anything else: network errors, unexpected responses, ...
    Unavailable(anyhow::Error),
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderError::RateLimited {
                retry_after: Some(retry_after),
            } => write!(f, "rate limited, retry after {retry_after:?}"),
            ProviderError::RateLimited { retry_after: None } => write!(f, "rate limited"),
            ProviderError::Unavailable(err) => write!(f, "{err:#}"),
        }
    }
}

impl From<ProviderError> for AppError {
    fn from(err: ProviderError) -> Self {
        tracing::warn!("provider request failed: {err}");
        AppError::ProviderUnavailable
    }
}

#[async_trait]
pub trait GameProvider: Send + Sync {
    /// Stored as `entries.provider`, e.g. `"steam"`.
    fn id(&self) -> &'static str;

    /// Games only, no DLCs or bundles.
    async fn search(&self, query: &str, region: &str) -> Result<Vec<GameSummary>, ProviderError>;

    /// `None` if the game does not exist.
    async fn details(
        &self,
        external_id: &str,
        region: &str,
    ) -> Result<Option<GameDetails>, ProviderError>;

    /// Current prices of several games in one region, never `Price::Loading`.
    /// A game missing from the result could not be fetched and is retried
    /// later.
    async fn prices(
        &self,
        external_ids: &[String],
        region: &str,
    ) -> Result<HashMap<String, Price>, ProviderError>;
}
