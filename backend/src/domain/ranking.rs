//! Score and order of a list's entries (UC-19, UC-20).

use std::cmp::Ordering;

use crate::domain::{
    entry::{EntryView, Vote},
    price::{Price, PriceAmount},
};

/// Sum of all votes plus one point per owner.
pub fn score(votes: &[Vote], owners: &[i64]) -> i64 {
    votes.iter().map(|vote| vote.value).sum::<i64>() + owners.len() as i64
}

/// What the group would still have to pay: current price times the members
/// who don't own the game yet. `None` if there is no price.
pub fn group_price_cents(view: &EntryView, member_count: i64) -> Option<i64> {
    match view.price {
        Some(Price::Free) => Some(0),
        Some(Price::Available(PriceAmount { final_cents, .. })) => {
            let non_owners = (member_count - view.owners.len() as i64).max(0);
            Some(final_cents * non_owners)
        }
        _ => None,
    }
}

/// Open entries by score (desc), group price (asc, missing last), date added;
/// then played entries, most recently played first.
pub fn sort(views: &mut [EntryView], member_count: i64) {
    views.sort_by(|a, b| {
        match (a.entry.played_at, b.entry.played_at) {
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            (Some(a_played), Some(b_played)) => b_played.cmp(&a_played),
            (None, None) => b.score.cmp(&a.score).then_with(|| {
                compare_prices(
                    group_price_cents(a, member_count),
                    group_price_cents(b, member_count),
                )
            }),
        }
        .then(a.entry.added_at.cmp(&b.entry.added_at))
        .then(a.entry.id.cmp(&b.entry.id))
    });
}

fn compare_prices(a: Option<i64>, b: Option<i64>) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeZone, Utc};

    use super::*;
    use crate::domain::entry::Entry;

    fn at(secs: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn view(id: i64, score: i64, price_cents: Option<i64>, owners: usize) -> EntryView {
        EntryView {
            entry: Entry {
                id,
                provider: price_cents.map(|_| "steam".to_owned()),
                external_id: price_cents.map(|_| id.to_string()),
                title: format!("Spiel {id}"),
                cover_url: None,
                banner_url: None,
                link_url: None,
                note: None,
                added_by: None,
                added_at: at(id),
                played_at: None,
                removed_at: None,
            },
            votes: Vec::new(),
            owners: (0..owners as i64).collect(),
            score,
            price: price_cents.map(|final_cents| {
                Price::Available(PriceAmount {
                    currency: "EUR".to_owned(),
                    final_cents,
                    initial_cents: final_cents,
                    discount_percent: 0,
                })
            }),
        }
    }

    fn ids(views: &[EntryView]) -> Vec<i64> {
        views.iter().map(|view| view.entry.id).collect()
    }

    #[test]
    fn score_counts_votes_and_owners() {
        let votes = [
            Vote {
                member_id: 1,
                value: 2,
            },
            Vote {
                member_id: 2,
                value: -1,
            },
            Vote {
                member_id: 3,
                value: 1,
            },
        ];
        assert_eq!(score(&votes, &[1, 4]), 4);
        assert_eq!(score(&[], &[]), 0);
    }

    #[test]
    fn sorts_by_score_first() {
        let mut views = vec![
            view(1, 1, None, 0),
            view(2, 3, None, 0),
            view(3, -1, None, 0),
        ];
        sort(&mut views, 3);
        assert_eq!(ids(&views), [2, 1, 3]);
    }

    #[test]
    fn ties_go_to_the_cheaper_group_price() {
        // 3 members: 10 € with 2 owners = 10 €, 4 € with none = 12 €,
        // 30 € owned by all = 0 €.
        let mut views = vec![
            view(1, 2, Some(400), 0),
            view(2, 2, Some(1000), 2),
            view(3, 2, Some(3000), 3),
        ];
        sort(&mut views, 3);
        assert_eq!(ids(&views), [3, 2, 1]);
    }

    #[test]
    fn free_games_cost_nothing() {
        let mut free = view(1, 0, None, 0);
        free.price = Some(Price::Free);
        let mut views = vec![view(2, 0, Some(1), 0), free];
        sort(&mut views, 3);
        assert_eq!(ids(&views), [1, 2]);
    }

    #[test]
    fn entries_without_price_come_after_priced_ones() {
        let mut loading = view(1, 0, None, 0);
        loading.price = Some(Price::Loading);
        let mut unavailable = view(2, 0, None, 0);
        unavailable.price = Some(Price::Unavailable);
        let manual = view(3, 0, None, 0);
        let priced = view(4, 0, Some(5000), 0);

        let mut views = vec![loading, unavailable, manual, priced];
        sort(&mut views, 3);
        // Without a price, the date added decides.
        assert_eq!(ids(&views), [4, 1, 2, 3]);
    }

    #[test]
    fn played_entries_come_last_most_recent_first() {
        let mut old = view(1, 10, None, 0);
        old.entry.played_at = Some(at(100));
        let mut recent = view(2, 0, None, 0);
        recent.entry.played_at = Some(at(200));
        let open = view(3, -5, None, 0);

        let mut views = vec![old, recent, open];
        sort(&mut views, 3);
        assert_eq!(ids(&views), [3, 2, 1]);
    }
}
