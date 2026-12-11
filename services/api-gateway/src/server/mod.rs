pub mod state;

use std::time::Duration;

use axum::{http::StatusCode, middleware::from_fn, routing::get, Extension, Json, Router};
use serde::Serialize;
use tower_http::{compression::CompressionLayer, timeout::TimeoutLayer};

use crate::{
    db,
    error::ApiError,
    middleware::{self, request_id::RequestId},
    modules, observability,
};

use self::state::AppState;

pub fn build_router(state: AppState) -> anyhow::Result<Router> {
    let cors_layer = middleware::cors::build_cors_layer(&state.config)?;
    // Placeholder for progressive rollout; use a stronger distributed limiter in a follow-up.
    let _rate_limit_placeholder = middleware::rate_limit::layer(&state.config.rate_limit);

    let v1_router = Router::new()
        .route("/meta", get(meta))
        .nest(
            "/identity",
            modules::identity::routes::router(state.clone()),
        )
        .nest("/academy", modules::academy::routes::router())
        .nest("/work", modules::work::routes::router())
        .nest("/earnings", modules::earnings::routes::router())
        .nest("/media", modules::media::routes::router())
        .with_state(state.clone());

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .nest("/v1", v1_router)
        .with_state(state.clone())
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(cors_layer)
        .layer(from_fn(middleware::security_headers::security_headers))
        .layer(observability::tracing::http_trace_layer())
        .layer(from_fn(middleware::request_id::request_id_middleware));

    Ok(app)
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    ok: bool,
    service: &'static str,
}

#[derive(Debug, Serialize)]
struct MetaResponse {
    version: &'static str,
    environment: String,
}

async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "api-gateway",
    })
}

async fn readyz(
    axum::extract::State(state): axum::extract::State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> Result<Json<HealthResponse>, ApiError> {
    db::readiness_check(&state.db)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(HealthResponse {
        ok: true,
        service: "api-gateway",
    }))
}

async fn meta(axum::extract::State(state): axum::extract::State<AppState>) -> Json<MetaResponse> {
    Json(MetaResponse {
        version: env!("CARGO_PKG_VERSION"),
        environment: state.config.environment.clone(),
    })
}
