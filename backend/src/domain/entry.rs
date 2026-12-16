use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::{
    domain::{price::Price, text},
    error::AppError,
};

pub const MAX_TITLE_LEN: usize = 200;
pub const MAX_NOTE_LEN: usize = 500;

/// A game on a list: either from a provider (`provider` and `external_id`
/// set) or a manual entry (both `None`).
#[derive(Debug, Serialize)]
pub struct Entry {
    pub id: i64,
    pub provider: Option<String>,
    pub external_id: Option<String>,
    pub title: String,
    pub cover_url: Option<String>,
    /// Wide background without title (Steam's library hero), provider games
    /// only. Manual entries use `cover_url` as background too.
    pub banner_url: Option<String>,
    pub link_url: Option<String>,
    pub note: Option<String>,
    /// `None` once the member has been removed ("von ehemaligem Mitglied").
    pub added_by: Option<i64>,
    pub added_at: DateTime<Utc>,
    pub played_at: Option<DateTime<Utc>>,
    pub removed_at: Option<DateTime<Utc>>,
}

impl Entry {
    pub fn is_manual(&self) -> bool {
        self.provider.is_none()
    }
}

/// An entry with everything the list view needs (UC-14, UC-19).
#[derive(Debug, Serialize)]
pub struct EntryView {
    #[serde(flatten)]
    pub entry: Entry,
    pub votes: Vec<Vote>,
    /// Ids of members who own the game.
    pub owners: Vec<i64>,
    pub score: i64,
    /// `None` for manual entries.
    pub price: Option<Price>,
}

#[derive(Debug, Serialize)]
pub struct Vote {
    pub member_id: i64,
    pub value: i64,
}

pub fn title(value: &str) -> Result<String, AppError> {
    text::required(value, MAX_TITLE_LEN, "title_empty", "title_too_long")
}

pub fn note(value: Option<&str>) -> Result<Option<String>, AppError> {
    text::optional(value, MAX_NOTE_LEN, "note_too_long")
}

/// Titles are unique per list across all entries. Besides case and spacing,
/// trademark signs are ignored, since provider titles usually carry them
/// ("Need for Speed™") and manual ones don't.
pub fn title_key(title: &str) -> String {
    let stripped: String = title
        .chars()
        .filter(|c| !matches!(c, '™' | '®' | '©'))
        .collect();
    text::key(&stripped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_key_ignores_trademarks_case_and_spacing() {
        assert_eq!(
            title_key("Need for Speed™ Most Wanted"),
            title_key("need for speed  most wanted")
        );
        assert_eq!(title_key("Tom Clancy's®"), "tom clancy's");
    }
}
