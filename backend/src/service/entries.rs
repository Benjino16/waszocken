use std::collections::HashMap;

use sqlx::SqlitePool;

use crate::{
    domain::{
        entry::{self, Entry, EntryView, Vote},
        price::Price,
        ranking, text,
    },
    error::{AppError, SqlxResultExt},
    provider::GameProvider,
    repo::{
        self,
        entries::{EntryFields, NewManualEntry, NewProviderEntry},
    },
    worker::price_queue::{PriceKey, PriceQueue, Priority},
};

const TITLE_TAKEN: &str = "entry_title_taken";
const MAX_EXTERNAL_ID_LEN: usize = 64;
/// Prices older than this are refreshed when the list is viewed (UC-15).
const PRICE_MAX_AGE_SECS: i64 = 60 * 60;

pub struct NewManual<'a> {
    pub title: &'a str,
    pub cover_url: Option<&'a str>,
    pub link_url: Option<&'a str>,
    pub note: Option<&'a str>,
    pub added_by: i64,
}

/// Partial update: `None` keeps a field, `Some(None)` clears an optional one.
#[derive(Default)]
pub struct Changes<'a> {
    pub title: Option<&'a str>,
    pub cover_url: Option<Option<&'a str>>,
    pub link_url: Option<Option<&'a str>>,
    pub note: Option<Option<&'a str>>,
}

/// UC-14, UC-19, UC-20. Entries with votes, owners, score and price, in list
/// order. Reads in one transaction for a consistent snapshot.
///
/// UC-15: viewing the list is what keeps its prices fresh. Missing and stale
/// prices are queued for the price worker; the response does not wait.
pub async fn list_active(
    db: &SqlitePool,
    provider: &dyn GameProvider,
    price_queue: &PriceQueue,
    list_id: i64,
) -> Result<Vec<EntryView>, AppError> {
    let mut tx = db.begin().await?;
    let region = repo::lists::get(&mut *tx, list_id).await?.region;
    let entries = repo::entries::list_active(&mut *tx, list_id).await?;
    let votes = repo::votes::for_list(&mut *tx, list_id).await?;
    let ownerships = repo::ownerships::for_list(&mut *tx, list_id).await?;
    let cached_prices = repo::prices::for_list(&mut *tx, list_id).await?;
    let member_count = repo::members::count(&mut *tx, list_id).await?;
    tx.commit().await?;

    let mut votes_by_entry: HashMap<i64, Vec<Vote>> = HashMap::new();
    for row in votes {
        votes_by_entry.entry(row.entry_id).or_default().push(Vote {
            member_id: row.member_id,
            value: row.value,
        });
    }
    let mut owners_by_entry: HashMap<i64, Vec<i64>> = HashMap::new();
    for row in ownerships {
        owners_by_entry
            .entry(row.entry_id)
            .or_default()
            .push(row.member_id);
    }

    let now = chrono::Utc::now().timestamp();
    let mut fetched_at: HashMap<i64, i64> = HashMap::new();
    let mut prices: HashMap<i64, Price> = HashMap::new();
    for cached in cached_prices {
        fetched_at.insert(cached.entry_id, cached.fetched_at);
        prices.insert(cached.entry_id, cached.price);
    }
    price_queue.enqueue(entries.iter().filter_map(|entry| {
        if entry.provider.as_deref() != Some(provider.id()) {
            return None;
        }
        let priority = match fetched_at.get(&entry.id) {
            None => Priority::Missing,
            Some(&at) if now - at >= PRICE_MAX_AGE_SECS => Priority::Stale,
            Some(_) => return None,
        };
        let key = PriceKey {
            region: region.clone(),
            external_id: entry.external_id.clone()?,
        };
        Some((key, priority))
    }));

    let mut views: Vec<EntryView> = entries
        .into_iter()
        .map(|entry| {
            let votes = votes_by_entry.remove(&entry.id).unwrap_or_default();
            let owners = owners_by_entry.remove(&entry.id).unwrap_or_default();
            let price =
                (!entry.is_manual()).then(|| prices.remove(&entry.id).unwrap_or(Price::Loading));
            EntryView {
                score: ranking::score(&votes, &owners),
                entry,
                votes,
                owners,
                price,
            }
        })
        .collect();
    ranking::sort(&mut views, member_count);
    Ok(views)
}

pub async fn list_removed(db: &SqlitePool, list_id: i64) -> Result<Vec<Entry>, AppError> {
    Ok(repo::entries::list_removed(db, list_id).await?)
}

/// UC-12, UC-13. Titles are unique per list across all entries.
pub async fn create_manual(
    db: &SqlitePool,
    list_id: i64,
    input: NewManual<'_>,
) -> Result<Entry, AppError> {
    let title = entry::title(input.title)?;
    let cover_url = text::optional_url(input.cover_url)?;
    let link_url = text::optional_url(input.link_url)?;
    let note = entry::note(input.note)?;

    let new = NewManualEntry {
        title: &title,
        title_key: &entry::title_key(&title),
        cover_url: cover_url.as_deref(),
        link_url: link_url.as_deref(),
        note: note.as_deref(),
        added_by: input.added_by,
    };
    repo::entries::insert_manual(db, list_id, new)
        .await
        .on_unique_violation(TITLE_TAKEN)?
        .ok_or(AppError::Validation("member_unknown"))
}

/// UC-11. Title, cover and link come from the provider. A game can be on a
/// list only once; if it was removed, it has to be restored instead.
pub async fn create_from_provider(
    db: &SqlitePool,
    provider: &dyn GameProvider,
    list_id: i64,
    external_id: &str,
    added_by: i64,
) -> Result<Entry, AppError> {
    let external_id = text::required(
        external_id,
        MAX_EXTERNAL_ID_LEN,
        "game_unknown",
        "game_unknown",
    )?;
    if let Some(existing) =
        repo::entries::find_by_provider(db, list_id, provider.id(), &external_id).await?
    {
        return Err(AppError::Conflict(if existing.removed_at.is_some() {
            "entry_removed"
        } else {
            "entry_exists"
        }));
    }
    // Checked again on insert; this just saves a provider request.
    if !repo::members::exists(db, list_id, added_by).await? {
        return Err(AppError::Validation("member_unknown"));
    }

    let region = repo::lists::get(db, list_id).await?.region;
    let details = provider
        .details(&external_id, &region)
        .await?
        .ok_or(AppError::Validation("game_unknown"))?;
    let title = entry::title(&details.title)?;
    // Provider data is not trusted to be safe to render either.
    let cover_url = text::optional_url(details.cover_url.as_deref()).unwrap_or(None);
    let banner_url = text::optional_url(details.banner_url.as_deref()).unwrap_or(None);
    let link_url = text::optional_url(details.link_url.as_deref()).unwrap_or(None);

    let new = NewProviderEntry {
        provider: provider.id(),
        external_id: &external_id,
        title: &title,
        title_key: &entry::title_key(&title),
        cover_url: cover_url.as_deref(),
        banner_url: banner_url.as_deref(),
        link_url: link_url.as_deref(),
        added_by,
    };
    repo::entries::insert_provider(db, list_id, new)
        .await
        .on_unique_violation(TITLE_TAKEN)?
        .ok_or(AppError::Validation("member_unknown"))
}

/// UC-13. The note can be changed on every entry; title, cover and link only
/// on manual entries, since provider entries take them from the provider.
pub async fn update(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    changes: Changes<'_>,
) -> Result<Entry, AppError> {
    let current = active(db, list_id, entry_id).await?;
    let touches_provider_data =
        changes.title.is_some() || changes.cover_url.is_some() || changes.link_url.is_some();
    if touches_provider_data && !current.is_manual() {
        return Err(AppError::Validation("provider_entry_readonly"));
    }

    let title = changes.title.map(entry::title).transpose()?;
    let title = title.unwrap_or(current.title);
    let cover_url = match changes.cover_url {
        Some(value) => text::optional_url(value)?,
        None => current.cover_url,
    };
    let link_url = match changes.link_url {
        Some(value) => text::optional_url(value)?,
        None => current.link_url,
    };
    let note = match changes.note {
        Some(value) => entry::note(value)?,
        None => current.note,
    };

    let fields = EntryFields {
        title: &title,
        title_key: &entry::title_key(&title),
        cover_url: cover_url.as_deref(),
        link_url: link_url.as_deref(),
        note: note.as_deref(),
    };
    repo::entries::update_fields(db, list_id, entry_id, fields)
        .await
        .on_unique_violation(TITLE_TAKEN)?
        .ok_or(AppError::NotFound)
}

/// UC-21 (`played = true`) and UC-22 (`played = false`).
pub async fn set_played(
    db: &SqlitePool,
    list_id: i64,
    entry_id: i64,
    played: bool,
) -> Result<Entry, AppError> {
    let played_at = played.then(|| chrono::Utc::now().timestamp());
    repo::entries::set_played(db, list_id, entry_id, played_at)
        .await?
        .ok_or(AppError::NotFound)
}

/// UC-23. Soft delete; the title stays taken so the entry can be restored.
pub async fn remove(db: &SqlitePool, list_id: i64, entry_id: i64) -> Result<(), AppError> {
    let now = chrono::Utc::now().timestamp();
    if repo::entries::remove(db, list_id, entry_id, now).await? {
        Ok(())
    } else {
        Err(AppError::NotFound)
    }
}

/// UC-24
pub async fn restore(db: &SqlitePool, list_id: i64, entry_id: i64) -> Result<Entry, AppError> {
    repo::entries::restore(db, list_id, entry_id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Removed entries are treated as missing for everything but restoring.
async fn active(db: &SqlitePool, list_id: i64, entry_id: i64) -> Result<Entry, AppError> {
    repo::entries::get(db, list_id, entry_id)
        .await?
        .filter(|entry| entry.removed_at.is_none())
        .ok_or(AppError::NotFound)
}
