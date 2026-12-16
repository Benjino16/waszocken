mod config;
mod db;
mod domain;
mod error;
mod provider;
mod repo;
mod service;
mod worker;

use tracing_subscriber::EnvFilter;

use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "waszocken=debug,info".into()),
        )
        .init();

    let config = Config::from_env()?;

    let db = db::connect(&config.database_url).await?;
    db::MIGRATOR.run(&db).await?;

    Ok(())
}
