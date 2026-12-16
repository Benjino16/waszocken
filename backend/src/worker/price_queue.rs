use std::{
    collections::{BTreeSet, HashSet},
    sync::{Arc, Mutex},
};

use tokio::sync::Notify;

/// A game's price in one region. Ordered by region first, so a batch for one
/// region can be taken from a contiguous range.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PriceKey {
    pub region: String,
    pub external_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// No price yet: the list shows "Preis wird geladen".
    Missing,
    /// A price exists but is outdated.
    Stale,
}

/// Prices waiting to be fetched (UC-15). In memory only: the database knows
/// what is missing or stale, so after a restart the next list access simply
/// enqueues it again.
///
/// Keys are deduplicated, including ones currently being fetched, so polling
/// clients don't cause repeated requests.
#[derive(Clone, Default)]
pub struct PriceQueue {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    state: Mutex<State>,
    notify: Notify,
}

#[derive(Default)]
struct State {
    missing: BTreeSet<PriceKey>,
    stale: BTreeSet<PriceKey>,
    in_flight: HashSet<PriceKey>,
}

impl PriceQueue {
    pub fn enqueue(&self, items: impl IntoIterator<Item = (PriceKey, Priority)>) {
        let mut added = false;
        {
            let mut state = self.inner.state.lock().unwrap();
            for (key, priority) in items {
                if state.in_flight.contains(&key) || state.missing.contains(&key) {
                    continue;
                }
                added |= match priority {
                    Priority::Missing => {
                        state.stale.remove(&key);
                        state.missing.insert(key)
                    }
                    Priority::Stale => state.stale.insert(key),
                };
            }
        }
        if added {
            self.inner.notify.notify_one();
        }
    }

    /// Takes up to `max` keys of one region, missing prices first, and marks
    /// them in flight. Hand them back with `finish`.
    pub fn take_batch(&self, max: usize) -> Option<(String, Vec<String>)> {
        let mut state = self.inner.state.lock().unwrap();
        let state = &mut *state;
        let source = if state.missing.is_empty() {
            &mut state.stale
        } else {
            &mut state.missing
        };
        let region = source.first()?.region.clone();
        let batch: Vec<PriceKey> = source
            .iter()
            .take_while(|key| key.region == region)
            .take(max)
            .cloned()
            .collect();
        for key in &batch {
            source.remove(key);
        }
        let external_ids = batch.iter().map(|key| key.external_id.clone()).collect();
        state.in_flight.extend(batch);
        Some((region, external_ids))
    }

    /// Marks keys as no longer in flight, whether they succeeded or not.
    pub fn finish(&self, region: &str, external_ids: &[String]) {
        let mut state = self.inner.state.lock().unwrap();
        for external_id in external_ids {
            state.in_flight.remove(&PriceKey {
                region: region.to_owned(),
                external_id: external_id.clone(),
            });
        }
    }

    /// Waits until something has been enqueued.
    pub async fn wait(&self) {
        self.inner.notify.notified().await;
    }

    pub fn is_empty(&self) -> bool {
        let state = self.inner.state.lock().unwrap();
        state.missing.is_empty() && state.stale.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(region: &str, id: &str) -> PriceKey {
        PriceKey {
            region: region.to_owned(),
            external_id: id.to_owned(),
        }
    }

    #[test]
    fn missing_prices_come_before_stale_ones() {
        let queue = PriceQueue::default();
        queue.enqueue([
            (key("DE", "1"), Priority::Stale),
            (key("US", "2"), Priority::Missing),
        ]);
        assert_eq!(queue.take_batch(10), Some(("US".into(), vec!["2".into()])));
        assert_eq!(queue.take_batch(10), Some(("DE".into(), vec!["1".into()])));
        assert_eq!(queue.take_batch(10), None);
    }

    #[test]
    fn batches_hold_one_region_up_to_max() {
        let queue = PriceQueue::default();
        queue.enqueue(
            ["1", "2", "3"]
                .map(|id| (key("DE", id), Priority::Missing))
                .into_iter()
                .chain([(key("US", "4"), Priority::Missing)]),
        );
        assert_eq!(
            queue.take_batch(2),
            Some(("DE".into(), vec!["1".into(), "2".into()]))
        );
        assert_eq!(queue.take_batch(2), Some(("DE".into(), vec!["3".into()])));
        assert_eq!(queue.take_batch(2), Some(("US".into(), vec!["4".into()])));
    }

    #[test]
    fn duplicates_and_in_flight_keys_are_ignored() {
        let queue = PriceQueue::default();
        queue.enqueue([(key("DE", "1"), Priority::Missing)]);
        queue.enqueue([(key("DE", "1"), Priority::Missing)]);
        let (region, ids) = queue.take_batch(10).unwrap();
        assert_eq!(ids.len(), 1);

        // Polling while the fetch is running does not enqueue it again.
        queue.enqueue([(key("DE", "1"), Priority::Missing)]);
        assert!(queue.is_empty());

        queue.finish(&region, &ids);
        queue.enqueue([(key("DE", "1"), Priority::Stale)]);
        assert!(!queue.is_empty());
    }

    #[test]
    fn missing_upgrades_a_stale_key() {
        let queue = PriceQueue::default();
        queue.enqueue([(key("DE", "1"), Priority::Stale)]);
        queue.enqueue([
            (key("DE", "1"), Priority::Missing),
            (key("DE", "2"), Priority::Stale),
        ]);
        assert_eq!(queue.take_batch(10), Some(("DE".into(), vec!["1".into()])));
    }
}
