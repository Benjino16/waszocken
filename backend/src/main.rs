mod api;
mod app;
mod config;
mod db;
mod domain;
mod error;
mod provider;
mod repo;
mod service;
#[cfg(test)]
mod test_util;
mod web;
mod worker;

use std::{net::SocketAddr, sync::Arc};

use tracing_subscriber::EnvFilter;

use crate::{
    app::AppState,
    config::{Config, ProviderKind},
    provider::{GameProvider, mock::MockProvider, steam::SteamProvider},
    worker::{maintenance::MaintenanceWorker, price_queue::PriceQueue, prices::PriceWorker},
};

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

    let provider: Arc<dyn GameProvider> = match config.provider {
        ProviderKind::Steam => Arc::new(SteamProvider::new()?),
        ProviderKind::Mock => Arc::new(MockProvider::with_sample_games()),
    };
    tracing::info!("using {:?} provider", config.provider);
    let price_queue = PriceQueue::default();
    tokio::spawn(PriceWorker::new(db.clone(), provider.clone(), price_queue.clone()).run());
    tokio::spawn(MaintenanceWorker::new(db.clone(), config.backup_dir, config.backup_keep).run());

    let state = AppState {
        db,
        provider,
        price_queue,
    };
    let app = app::router(state, config.client_ip_header);

    let addr: SocketAddr = config.bind_addr;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on {addr}");
    // ConnectInfo is needed by the rate limiter when no client IP header is configured.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

/// Ctrl+C, or SIGTERM from `docker stop`. As PID 1 in a container the
/// process gets no default signal handling, so SIGTERM must be handled here.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                tracing::warn!("cannot listen for SIGTERM: {err}");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}
