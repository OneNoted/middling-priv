mod catalog;
mod config;
mod error;
mod models;
mod routes;
mod services;
mod storage;

use std::sync::Arc;

use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    error::AppResult,
    routes::{AppState, router},
    services::{AnalysisService, ContentService, EconomyService, MarketService},
    storage::Storage,
};

pub async fn run() -> AppResult<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "middling_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let storage = Storage::initialize(&config).await?;
    let market = Arc::new(MarketService::new(&config, storage.pool()));
    let content = Arc::new(ContentService::new(&config));
    let economy = Arc::new(EconomyService::new());
    let analysis = Arc::new(AnalysisService::new());

    market.clone().spawn();
    content.clone().spawn();

    let state = AppState {
        config: config.clone(),
        storage,
        market,
        content,
        economy,
        analysis,
    };

    let listener = TcpListener::bind(config.bind_addr()?).await?;
    tracing::info!("Rust API listening on {}", listener.local_addr()?);
    axum::serve(listener, router(state))
        .await
        .map_err(|error| error::AppError::Internal(error.to_string()))
}
