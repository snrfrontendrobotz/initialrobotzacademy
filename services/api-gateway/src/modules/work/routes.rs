use axum::{routing::get, Json, Router};

use super::dto::WorkStatus;

pub fn router() -> Router<crate::server::state::AppState> {
    Router::new().route("/status", get(status))
}

async fn status() -> Json<WorkStatus> {
    Json(super::service::status())
}
