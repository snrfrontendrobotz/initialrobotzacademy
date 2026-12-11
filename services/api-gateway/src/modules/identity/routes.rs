use axum::{
    extract::State,
    middleware::from_fn_with_state,
    routing::{get, post},
    Extension, Json, Router,
};
use serde::Serialize;

use crate::{
    error::ApiError,
    middleware::{auth, request_id::RequestId},
    util::validate::validate_payload,
};

use super::dto::{
    AdminUpdateRobotzPayConfigRequest, CreateUserRequest, CreateUserResponse,
    RobotzPayConfigResponse, SiwsNonceResponse, SiwsVerifyRequest, SiwsVerifyResponse,
};

pub fn router(state: crate::server::state::AppState) -> Router<crate::server::state::AppState> {
    let admin_routes = Router::new()
        .route(
            "/robotzpay-config",
            get(get_robotzpay_config).put(update_robotzpay_config),
        )
        .layer(from_fn_with_state(
            state.clone(),
            auth::require_admin_api_token,
        ));

    Router::new()
        .route("/users", post(create_user))
        .route("/me", get(me))
        .route("/siws/nonce", get(siws_nonce))
        .route("/siws/verify", post(siws_verify))
        .nest("/admin", admin_routes)
}

async fn create_user(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<CreateUserResponse>, ApiError> {
    validate_payload(&payload).map_err(|error| error.with_request_id(request_id.0.clone()))?;

    let user = super::service::create_user(&state.db, payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(CreateUserResponse { user }))
}

async fn me(Extension(request_id): Extension<RequestId>) -> Result<Json<MeResponse>, ApiError> {
    Err(ApiError::unauthorized("auth not implemented yet").with_request_id(request_id.0))
}

async fn siws_nonce() -> Json<SiwsNonceResponse> {
    Json(super::service::generate_siws_nonce())
}

async fn siws_verify(
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<SiwsVerifyRequest>,
) -> Result<Json<SiwsVerifyResponse>, ApiError> {
    validate_payload(&payload).map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(SiwsVerifyResponse { success: true }))
}

async fn get_robotzpay_config(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Extension(admin): Extension<auth::AdminPrincipal>,
) -> Result<Json<RobotzPayConfigResponse>, ApiError> {
    tracing::info!(actor = %admin.actor, "fetching robotzpay config");
    let config = super::service::get_active_robotzpay_config(&state.db)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;
    Ok(Json(config))
}

async fn update_robotzpay_config(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Extension(admin): Extension<auth::AdminPrincipal>,
    Json(payload): Json<AdminUpdateRobotzPayConfigRequest>,
) -> Result<Json<RobotzPayConfigResponse>, ApiError> {
    validate_payload(&payload).map_err(|error| error.with_request_id(request_id.0.clone()))?;

    tracing::info!(actor = %admin.actor, "updating robotzpay config");
    let config = super::service::update_robotzpay_config(&state.db, &payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(config))
}

#[derive(Debug, Serialize)]
struct MeResponse {
    authenticated: bool,
}
