use axum::{routing::get, Json, Router};

use super::dto::EarningsStatus;

pub fn router() -> Router<crate::server::state::AppState> {
    Router::new().route("/status", get(status))
}

async fn status() -> Json<EarningsStatus> {
    Json(super::service::status())
}
