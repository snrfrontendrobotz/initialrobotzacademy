pub mod config;
pub mod db;
pub mod error;
pub mod middleware;
pub mod modules;
pub mod observability;
pub mod server;
pub mod storage;
pub mod util;

use std::sync::Arc;

use anyhow::Context;
use axum::Router;
use config::AppConfig;
use server::state::AppState;

pub async fn build_app(config: AppConfig) -> anyhow::Result<Router> {
    let db_pool = db::create_pool(&config.database)
        .await
        .context("failed to initialize database pool")?;

    if config.database.auto_migrate {
        db::run_migrations(&db_pool)
            .await
            .context("failed to run database migrations")?;
    }

    let storage = storage::build_storage(&config)
        .await
        .context("failed to initialize storage backend")?;

    let state = AppState::new(Arc::new(config), db_pool, storage);
    server::build_router(state)
}
