use std::{net::SocketAddr, path::PathBuf};

use anyhow::Context;
use axum::http::HeaderName;

pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    /// Header the reverse proxy sets to the client IP (e.g. `X-Real-IP`), used for
    /// rate limiting. The proxy must overwrite it, otherwise clients can spoof it.
    /// If unset, the peer address of the connection is used.
    pub client_ip_header: Option<HeaderName>,
    pub provider: ProviderKind,
    /// Where the daily backups go (UC-26).
    pub backup_dir: PathBuf,
    /// How many daily backups to keep, at least 1.
    pub backup_keep: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    Steam,
    /// Sample games without network access, for local frontend work.
    Mock,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url =
            std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data/waszocken.db".into());
        let bind_addr = std::env::var("BIND_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:3000".into())
            .parse()
            .context("invalid BIND_ADDR")?;
        let client_ip_header = std::env::var("CLIENT_IP_HEADER")
            .ok()
            .map(|name| name.parse())
            .transpose()
            .context("invalid CLIENT_IP_HEADER")?;
        let provider = match std::env::var("PROVIDER").as_deref() {
            Ok("steam") | Err(_) => ProviderKind::Steam,
            Ok("mock") => ProviderKind::Mock,
            Ok(other) => anyhow::bail!("invalid PROVIDER {other:?}, expected steam or mock"),
        };

        let backup_dir = std::env::var("BACKUP_DIR")
            .unwrap_or_else(|_| "data/backups".into())
            .into();
        let backup_keep = match std::env::var("BACKUP_KEEP") {
            Ok(value) => value
                .parse()
                .ok()
                .filter(|&keep: &usize| keep >= 1)
                .with_context(|| format!("invalid BACKUP_KEEP {value:?}, expected at least 1"))?,
            Err(_) => 7,
        };

        Ok(Self {
            database_url,
            bind_addr,
            client_ip_header,
            provider,
            backup_dir,
            backup_keep,
        })
    }
}
