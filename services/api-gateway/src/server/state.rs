use std::sync::Arc;

use sqlx::PgPool;

use crate::{config::AppConfig, storage::Storage};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: PgPool,
    pub storage: Arc<dyn Storage>,
}

impl AppState {
    pub fn new(config: Arc<AppConfig>, db: PgPool, storage: Arc<dyn Storage>) -> Self {
        Self {
            config,
            db,
            storage,
        }
    }
}
