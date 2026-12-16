use sqlx::SqliteExecutor;

use crate::domain::price::{Price, PriceAmount};

pub struct CachedPrice {
    pub entry_id: i64,
    /// Never `Loading`.
    pub price: Price,
    pub fetched_at: i64,
}

struct PriceRow {
    entry_id: i64,
    currency: Option<String>,
    final_cents: Option<i64>,
    initial_cents: Option<i64>,
    discount_percent: Option<i64>,
    is_free: bool,
    fetched_at: i64,
}

/// Cached prices of the list's provider entries in the list's region.
/// Entries without a row have not been fetched yet.
pub async fn for_list(db: impl SqliteExecutor<'_>, list_id: i64) -> sqlx::Result<Vec<CachedPrice>> {
    let rows = sqlx::query_as!(
        PriceRow,
        r#"SELECT e.id AS entry_id, p.currency, p.final_cents, p.initial_cents,
                p.discount_percent, p.is_free AS "is_free: bool", p.fetched_at
         FROM entries e
         JOIN lists l ON l.id = e.list_id
         JOIN game_prices p
           ON p.provider = e.provider AND p.external_id = e.external_id AND p.region = l.region
         WHERE e.list_id = ? AND e.removed_at IS NULL"#,
        list_id
    )
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            // The schema guarantees the price fields are all set or all NULL.
            let price = match (
                row.currency,
                row.final_cents,
                row.initial_cents,
                row.discount_percent,
            ) {
                (
                    Some(currency),
                    Some(final_cents),
                    Some(initial_cents),
                    Some(discount_percent),
                ) => Price::Available(PriceAmount {
                    currency,
                    final_cents,
                    initial_cents,
                    discount_percent,
                }),
                _ if row.is_free => Price::Free,
                _ => Price::Unavailable,
            };
            CachedPrice {
                entry_id: row.entry_id,
                price,
                fetched_at: row.fetched_at,
            }
        })
        .collect())
}

/// Stores a fetched price. `Price::Loading` is not a fetch result and is
/// stored like `Unavailable`.
pub async fn upsert(
    db: impl SqliteExecutor<'_>,
    provider: &str,
    external_id: &str,
    region: &str,
    price: &Price,
    fetched_at: i64,
) -> sqlx::Result<()> {
    let amount = match price {
        Price::Available(amount) => Some(amount),
        _ => None,
    };
    let is_free = matches!(price, Price::Free);
    let currency = amount.map(|amount| amount.currency.as_str());
    let final_cents = amount.map(|amount| amount.final_cents);
    let initial_cents = amount.map(|amount| amount.initial_cents);
    let discount_percent = amount.map(|amount| amount.discount_percent);
    sqlx::query!(
        "INSERT INTO game_prices
           (provider, external_id, region, currency, final_cents, initial_cents,
            discount_percent, is_free, fetched_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (provider, external_id, region) DO UPDATE SET
           currency = excluded.currency,
           final_cents = excluded.final_cents,
           initial_cents = excluded.initial_cents,
           discount_percent = excluded.discount_percent,
           is_free = excluded.is_free,
           fetched_at = excluded.fetched_at",
        provider,
        external_id,
        region,
        currency,
        final_cents,
        initial_cents,
        discount_percent,
        is_free,
        fetched_at
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes prices that no active entry of a list in the same region uses (UC-25).
pub async fn delete_orphaned(db: impl SqliteExecutor<'_>) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "DELETE FROM game_prices AS p WHERE NOT EXISTS (
           SELECT 1 FROM entries e JOIN lists l ON l.id = e.list_id
           WHERE e.provider = p.provider AND e.external_id = p.external_id
             AND e.removed_at IS NULL AND l.region = p.region)"
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}
