use axum::{
    extract::{Path, State},
    routing::{get, post},
    Extension, Json, Router,
};
use bytes::Bytes;
use uuid::Uuid;

use crate::{error::ApiError, middleware::request_id::RequestId, util::validate::validate_payload};

use super::dto::{
    CreateVideoSessionRequest, FinalizeUploadRequest, InitUploadRequest, InitUploadResponse,
    UploadResponse, VideoSessionResponse,
};

pub fn router() -> Router<crate::server::state::AppState> {
    Router::new()
        .route("/uploads/init", post(init_upload))
        .route("/uploads/finalize", post(finalize_upload))
        .route("/uploads/:id", get(get_upload))
        .route("/uploads/:id/bytes", post(upload_bytes))
        .route("/video-sessions", post(create_video_session))
        .route("/video-sessions/:id", get(get_video_session))
}

async fn init_upload(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<InitUploadRequest>,
) -> Result<Json<InitUploadResponse>, ApiError> {
    validate_payload(&payload).map_err(|error| error.with_request_id(request_id.0.clone()))?;

    let response = super::service::init_upload(&state, payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(response))
}

async fn finalize_upload(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<FinalizeUploadRequest>,
) -> Result<Json<UploadResponse>, ApiError> {
    let upload = super::service::finalize_upload(&state, payload.upload_id)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(UploadResponse { upload }))
}

async fn get_upload(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(upload_id): Path<Uuid>,
) -> Result<Json<UploadResponse>, ApiError> {
    let upload = super::service::get_upload(&state, upload_id)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(UploadResponse { upload }))
}

async fn upload_bytes(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(upload_id): Path<Uuid>,
    body: Bytes,
) -> Result<Json<UploadResponse>, ApiError> {
    let upload = super::service::upload_bytes(&state, upload_id, body)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(UploadResponse { upload }))
}

async fn create_video_session(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(payload): Json<CreateVideoSessionRequest>,
) -> Result<Json<VideoSessionResponse>, ApiError> {
    validate_payload(&payload).map_err(|error| error.with_request_id(request_id.0.clone()))?;

    let video_session = super::service::create_video_session(&state, payload)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(VideoSessionResponse { video_session }))
}

async fn get_video_session(
    State(state): State<crate::server::state::AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(session_id): Path<Uuid>,
) -> Result<Json<VideoSessionResponse>, ApiError> {
    let video_session = super::service::get_video_session(&state, session_id)
        .await
        .map_err(|error| error.with_request_id(request_id.0.clone()))?;

    Ok(Json(VideoSessionResponse { video_session }))
}
