use serde::Serialize;

/// A price in cents with its ISO 4217 currency (NF-4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PriceAmount {
    pub currency: String,
    pub final_cents: i64,
    pub initial_cents: i64,
    pub discount_percent: i64,
}

/// Price of a provider game in the list's region.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Price {
    /// Not fetched yet ("Preis wird geladen").
    Loading,
    /// The game has no price in this region (not sold there, not released yet).
    Unavailable,
    Free,
    Available(PriceAmount),
}
