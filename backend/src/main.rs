mod config;
mod error;

use tracing_subscriber::EnvFilter;

use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "waszocken=debug,info".into()),
        )
        .init();

    let _config = Config::from_env()?;

    Ok(())
}
