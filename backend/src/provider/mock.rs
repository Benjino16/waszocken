use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};

use async_trait::async_trait;

use crate::{
    domain::price::{Price, PriceAmount},
    provider::{GameDetails, GameProvider, GameSummary, ProviderError},
};

/// In-memory provider for tests and local development. Prices are the same
/// in every region.
#[derive(Default)]
pub struct MockProvider {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    games: Vec<(GameDetails, Price)>,
    failure: Option<Failure>,
    price_requests: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum Failure {
    RateLimited,
    Unavailable,
}

impl MockProvider {
    /// A few games to play with locally.
    pub fn with_sample_games() -> Self {
        let mock = Self::default();
        mock.add_game("892970", "Valheim", Price::Available(eur(1999)));
        mock.add_game("105600", "Terraria", Price::Available(eur(499)));
        mock.add_game("413150", "Stardew Valley", Price::Available(eur(1399)));
        mock.add_game("1172470", "Apex Legends", Price::Free);
        mock.add_game("990080", "Hogwarts Legacy", Price::Unavailable);
        mock
    }

    /// Adds a game with the same price in every region.
    pub fn add_game(&self, external_id: &str, title: &str, price: Price) {
        let details = GameDetails {
            external_id: external_id.to_owned(),
            title: title.to_owned(),
            cover_url: Some(format!("https://example.com/{external_id}.jpg")),
            banner_url: Some(format!("https://example.com/{external_id}_hero.jpg")),
            link_url: Some(format!("https://example.com/app/{external_id}")),
        };
        self.state().games.push((details, price));
    }

    #[cfg(test)]
    pub fn set_price(&self, external_id: &str, price: Price) {
        let mut state = self.state();
        let game = state
            .games
            .iter_mut()
            .find(|(details, _)| details.external_id == external_id)
            .expect("unknown mock game");
        game.1 = price;
    }

    /// Makes every call fail until reset with `None`.
    #[cfg(test)]
    pub fn set_failure(&self, failure: Option<Failure>) {
        self.state().failure = failure;
    }

    /// `(region, external_ids)` of every `prices` call so far.
    #[cfg(test)]
    pub fn price_requests(&self) -> Vec<(String, Vec<String>)> {
        self.state().price_requests.clone()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    fn check_failing(&self) -> Result<(), ProviderError> {
        match self.state().failure {
            None => Ok(()),
            Some(Failure::RateLimited) => Err(ProviderError::RateLimited {
                retry_after: Some(std::time::Duration::from_secs(30)),
            }),
            Some(Failure::Unavailable) => {
                Err(ProviderError::Unavailable(anyhow::anyhow!("mock failure")))
            }
        }
    }
}

pub fn eur(cents: i64) -> PriceAmount {
    PriceAmount {
        currency: "EUR".to_owned(),
        final_cents: cents,
        initial_cents: cents,
        discount_percent: 0,
    }
}

#[async_trait]
impl GameProvider for MockProvider {
    fn id(&self) -> &'static str {
        "steam"
    }

    async fn search(&self, query: &str, _region: &str) -> Result<Vec<GameSummary>, ProviderError> {
        self.check_failing()?;
        let query = query.to_lowercase();
        Ok(self
            .state()
            .games
            .iter()
            .filter(|(details, _)| details.title.to_lowercase().contains(&query))
            .map(|(details, _)| GameSummary {
                external_id: details.external_id.clone(),
                title: details.title.clone(),
                cover_url: details.cover_url.clone(),
            })
            .collect())
    }

    async fn details(
        &self,
        external_id: &str,
        _region: &str,
    ) -> Result<Option<GameDetails>, ProviderError> {
        self.check_failing()?;
        Ok(self
            .state()
            .games
            .iter()
            .find(|(details, _)| details.external_id == external_id)
            .map(|(details, _)| details.clone()))
    }

    async fn prices(
        &self,
        external_ids: &[String],
        region: &str,
    ) -> Result<HashMap<String, Price>, ProviderError> {
        self.check_failing()?;
        let mut state = self.state();
        state
            .price_requests
            .push((region.to_owned(), external_ids.to_vec()));
        Ok(state
            .games
            .iter()
            .filter(|(details, _)| external_ids.contains(&details.external_id))
            .map(|(details, price)| (details.external_id.clone(), price.clone()))
            .collect())
    }
}
