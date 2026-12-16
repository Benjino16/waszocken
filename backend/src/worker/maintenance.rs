use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::Context;
use chrono::{DateTime, Months, NaiveDate, Utc};
use sqlx::SqlitePool;
use tokio::time::MissedTickBehavior;

use crate::repo;

const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// Lists without activity for this long are deleted (UC-25).
const INACTIVE_MONTHS: u32 = 12;
const BACKUP_PREFIX: &str = "waszocken-";
const BACKUP_SUFFIX: &str = ".db";
const BACKUP_DATE_FORMAT: &str = "%Y-%m-%d";

/// Daily cleanup (UC-25) and backup (UC-26). Runs once at startup and then
/// every 24 hours.
pub struct MaintenanceWorker {
    db: SqlitePool,
    backup_dir: PathBuf,
    backup_keep: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CleanupStats {
    pub lists: u64,
    pub prices: u64,
}

impl MaintenanceWorker {
    pub fn new(db: SqlitePool, backup_dir: PathBuf, backup_keep: usize) -> Self {
        Self {
            db,
            backup_dir,
            backup_keep: backup_keep.max(1),
        }
    }

    pub async fn run(self) {
        let mut interval = tokio::time::interval(INTERVAL);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            self.run_once(Utc::now()).await;
        }
    }

    /// Runs cleanup and backup; a failure of one does not stop the other.
    pub async fn run_once(&self, now: DateTime<Utc>) {
        match self.cleanup(now).await {
            Ok(stats) => tracing::info!(
                "cleanup deleted {} inactive lists and {} unused prices",
                stats.lists,
                stats.prices
            ),
            Err(err) => tracing::error!("cleanup failed: {err:#}"),
        }
        match self.backup(now.date_naive()).await {
            Ok(Some(path)) => tracing::info!("backup written to {}", path.display()),
            Ok(None) => tracing::debug!("backup for today already exists"),
            Err(err) => tracing::error!("backup failed: {err:#}"),
        }
    }

    /// UC-25: deletes lists inactive for 12 months, then prices that no
    /// active entry uses any more.
    pub async fn cleanup(&self, now: DateTime<Utc>) -> sqlx::Result<CleanupStats> {
        let cutoff = now
            .checked_sub_months(Months::new(INACTIVE_MONTHS))
            .unwrap_or(DateTime::<Utc>::MIN_UTC)
            .timestamp();
        let mut tx = self.db.begin().await?;
        let lists = repo::lists::delete_inactive(&mut *tx, cutoff).await?;
        let prices = repo::prices::delete_orphaned(&mut *tx).await?;
        tx.commit().await?;
        Ok(CleanupStats { lists, prices })
    }

    /// UC-26: writes one backup per day with `VACUUM INTO` and keeps the
    /// newest `backup_keep`. Returns the new file, or `None` if today's
    /// backup already exists (e.g. after a restart).
    pub async fn backup(&self, today: NaiveDate) -> anyhow::Result<Option<PathBuf>> {
        let name = format!(
            "{BACKUP_PREFIX}{}{BACKUP_SUFFIX}",
            today.format(BACKUP_DATE_FORMAT)
        );
        let path = self.backup_dir.join(&name);

        let written = if tokio::fs::try_exists(&path).await? {
            None
        } else {
            tokio::fs::create_dir_all(&self.backup_dir)
                .await
                .with_context(|| format!("creating {}", self.backup_dir.display()))?;
            // Written under a temporary name first, so a half-written file is
            // never taken for a backup.
            let tmp = self.backup_dir.join(format!("{name}.tmp"));
            remove_if_exists(&tmp).await?;
            let tmp_str = tmp
                .to_str()
                .with_context(|| format!("backup path {} is not UTF-8", tmp.display()))?;
            sqlx::query("VACUUM INTO ?")
                .bind(tmp_str)
                .execute(&self.db)
                .await
                .context("VACUUM INTO")?;
            tokio::fs::rename(&tmp, &path).await?;
            Some(path)
        };

        self.prune().await?;
        Ok(written)
    }

    /// Deletes all but the newest `backup_keep` backups. Other files in the
    /// directory are left alone.
    async fn prune(&self) -> anyhow::Result<()> {
        let mut backups = Vec::new();
        let mut dir = tokio::fs::read_dir(&self.backup_dir).await?;
        while let Some(entry) = dir.next_entry().await? {
            let file_name = entry.file_name();
            let Some(date) = file_name.to_str().and_then(backup_date) else {
                continue;
            };
            backups.push((date, entry.path()));
        }
        backups.sort_unstable_by_key(|(date, _)| std::cmp::Reverse(*date));
        for (_, path) in backups.into_iter().skip(self.backup_keep) {
            remove_if_exists(&path).await?;
            tracing::info!("deleted old backup {}", path.display());
        }
        Ok(())
    }
}

/// The date of a backup file name like `waszocken-2026-12-16.db`.
fn backup_date(file_name: &str) -> Option<NaiveDate> {
    let date = file_name
        .strip_prefix(BACKUP_PREFIX)?
        .strip_suffix(BACKUP_SUFFIX)?;
    NaiveDate::parse_from_str(date, BACKUP_DATE_FORMAT).ok()
}

async fn remove_if_exists(path: &Path) -> std::io::Result<()> {
    match tokio::fs::remove_file(path).await {
        Err(err) if err.kind() != ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

    use super::*;

    async fn insert_list(db: &SqlitePool, region: &str, last_activity_at: i64) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO lists (token_hash, name, region, last_activity_at)
             VALUES (randomblob(32), 'Liste', ?, ?) RETURNING id",
        )
        .bind(region)
        .bind(last_activity_at)
        .fetch_one(db)
        .await
        .unwrap()
    }

    async fn insert_entry(db: &SqlitePool, list_id: i64, external_id: &str, removed: bool) {
        sqlx::query(
            "INSERT INTO entries (list_id, provider, external_id, title, title_key, removed_at)
             VALUES (?, 'steam', ?, ?, ?, ?)",
        )
        .bind(list_id)
        .bind(external_id)
        .bind(external_id)
        .bind(external_id)
        .bind(removed.then_some(1_i64))
        .execute(db)
        .await
        .unwrap();
    }

    async fn insert_price(db: &SqlitePool, external_id: &str, region: &str) {
        sqlx::query(
            "INSERT INTO game_prices (provider, external_id, region, is_free)
             VALUES ('steam', ?, ?, 1)",
        )
        .bind(external_id)
        .bind(region)
        .execute(db)
        .await
        .unwrap();
    }

    /// Runs a `SELECT count(*)` query.
    async fn count(db: &SqlitePool, query: &'static str) -> i64 {
        sqlx::query_scalar(query).fetch_one(db).await.unwrap()
    }

    /// A fresh directory under the system temp dir, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "waszocken-backup-test-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[sqlx::test]
    async fn cleanup_deletes_lists_inactive_for_12_months(db: SqlitePool) {
        let now = Utc::now();
        let year_ago = now.checked_sub_months(Months::new(12)).unwrap().timestamp();
        let stale = insert_list(&db, "DE", year_ago - 60).await;
        let active = insert_list(&db, "DE", year_ago + 60).await;
        insert_entry(&db, stale, "1", false).await;
        insert_entry(&db, active, "2", false).await;
        sqlx::query("INSERT INTO members (list_id, name, name_key) VALUES (?, 'Jörg', 'jörg')")
            .bind(stale)
            .execute(&db)
            .await
            .unwrap();

        let worker = MaintenanceWorker::new(db.clone(), PathBuf::new(), 7);
        let stats = worker.cleanup(now).await.unwrap();

        assert_eq!(stats.lists, 1);
        let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM lists")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(ids, [active]);
        assert_eq!(count(&db, "SELECT count(*) FROM entries").await, 1);
        assert_eq!(count(&db, "SELECT count(*) FROM members").await, 0);
    }

    #[sqlx::test]
    async fn cleanup_deletes_prices_no_active_entry_uses(db: SqlitePool) {
        let now = Utc::now().timestamp();
        let de = insert_list(&db, "DE", now).await;
        let us = insert_list(&db, "US", now).await;
        insert_entry(&db, de, "used", false).await;
        insert_entry(&db, us, "used_in_us", false).await;
        insert_entry(&db, de, "removed", true).await;

        insert_price(&db, "used", "DE").await;
        insert_price(&db, "used_in_us", "US").await;
        // Same game, but no list in that region has it.
        insert_price(&db, "used", "US").await;
        insert_price(&db, "removed", "DE").await;
        insert_price(&db, "unknown", "DE").await;

        let worker = MaintenanceWorker::new(db.clone(), PathBuf::new(), 7);
        let stats = worker.cleanup(Utc::now()).await.unwrap();

        assert_eq!(
            stats,
            CleanupStats {
                lists: 0,
                prices: 3
            }
        );
        let mut left: Vec<(String, String)> =
            sqlx::query_as("SELECT external_id, region FROM game_prices")
                .fetch_all(&db)
                .await
                .unwrap();
        left.sort();
        assert_eq!(
            left,
            [
                ("used".into(), "DE".into()),
                ("used_in_us".into(), "US".into())
            ]
        );
    }

    #[sqlx::test]
    async fn backup_writes_a_readable_copy_once_per_day(db: SqlitePool) {
        insert_list(&db, "DE", Utc::now().timestamp()).await;
        let dir = TempDir::new();
        let backup_dir = dir.0.join("backups");
        let worker = MaintenanceWorker::new(db, backup_dir.clone(), 7);

        let path = worker.backup(date(16)).await.unwrap().unwrap();
        assert_eq!(path, backup_dir.join("waszocken-2026-12-16.db"));
        // A restart on the same day does not write another one.
        assert_eq!(worker.backup(date(16)).await.unwrap(), None);
        assert_eq!(file_names(&backup_dir), ["waszocken-2026-12-16.db"]);

        let copy = SqlitePool::connect_with(SqliteConnectOptions::new().filename(&path))
            .await
            .unwrap();
        assert_eq!(count(&copy, "SELECT count(*) FROM lists").await, 1);
    }

    #[sqlx::test]
    async fn backup_keeps_only_the_newest(db: SqlitePool) {
        let dir = TempDir::new();
        std::fs::write(dir.0.join("notes.txt"), "").unwrap();
        let worker = MaintenanceWorker::new(db, dir.0.clone(), 2);

        for day in [13, 14, 15, 16] {
            worker.backup(date(day)).await.unwrap();
        }

        assert_eq!(
            file_names(&dir.0),
            [
                "notes.txt",
                "waszocken-2026-12-15.db",
                "waszocken-2026-12-16.db"
            ]
        );
    }
}
