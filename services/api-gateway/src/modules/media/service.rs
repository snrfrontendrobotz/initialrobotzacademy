use bytes::Bytes;
use uuid::Uuid;

use crate::{
    error::ApiError,
    server::state::AppState,
    storage::PrepareUploadInput,
    util::{sanitize, time},
};

use super::{
    dto::{
        CreateVideoSessionRequest, InitUploadRequest, InitUploadResponse, UploadDto,
        VideoSessionDto,
    },
    models::{MediaUpload, MediaVideoSession},
    repo,
};

pub async fn init_upload(
    state: &AppState,
    payload: InitUploadRequest,
) -> Result<InitUploadResponse, ApiError> {
    let requested_size = u64::try_from(payload.size_bytes)
        .map_err(|_| ApiError::bad_request("size_bytes must be positive"))?;

    if requested_size > state.config.upload.max_upload_bytes {
        return Err(ApiError::bad_request(format!(
            "upload exceeds max size of {} MB",
            state.config.upload.max_upload_mb
        )));
    }

    let mime = sanitize::ensure_allowed_mime(&payload.mime, &state.config.upload.allowed_mime)?;
    let sanitized_filename = sanitize::sanitize_filename(&payload.filename);

    let upload_id = Uuid::new_v4();
    let storage_key = format!(
        "media/{}/{}/{}_{}",
        payload.kind.as_str(),
        time::now_utc().date(),
        upload_id,
        sanitized_filename
    );

    let prepared = state
        .storage
        .prepare_upload(PrepareUploadInput {
            upload_id,
            storage_key: storage_key.clone(),
            mime: mime.clone(),
            size_bytes: payload.size_bytes,
        })
        .await?;

    let upload_url = prepared.upload_url.clone().unwrap_or_else(|| {
        format!(
            "{}/v1/media/uploads/{}/bytes",
            state.config.server.public_base_url.trim_end_matches('/'),
            upload_id
        )
    });

    let upload = repo::insert_upload(
        &state.db,
        repo::NewMediaUpload {
            id: upload_id,
            owner_user_id: None,
            kind: payload.kind.as_str().to_owned(),
            original_filename: payload.filename,
            sanitized_filename,
            mime,
            size_bytes: payload.size_bytes,
            checksum: payload.checksum,
            storage_driver: state.storage.driver_name().to_owned(),
            storage_key: storage_key.clone(),
            storage_url: None,
            upload_url: Some(upload_url.clone()),
            metadata: serde_json::json!({}),
        },
    )
    .await?;

    Ok(InitUploadResponse {
        upload_id,
        upload_url,
        method: prepared.method,
        headers: prepared.headers,
        expires_at: prepared.expires_at.map(time::format_rfc3339),
        storage_key: upload.storage_key,
    })
}

pub async fn finalize_upload(state: &AppState, upload_id: Uuid) -> Result<UploadDto, ApiError> {
    let upload = repo::get_upload(&state.db, upload_id)
        .await?
        .ok_or_else(|| ApiError::not_found("upload not found"))?;

    if upload.status == "uploaded" {
        return Ok(to_upload_dto(upload));
    }

    let exists = state.storage.object_exists(&upload.storage_key).await?;
    if !exists {
        return Err(ApiError::conflict(
            "upload bytes are not available in storage yet",
        ));
    }

    let updated = repo::mark_upload_uploaded(&state.db, upload_id).await?;
    Ok(to_upload_dto(updated))
}

pub async fn get_upload(state: &AppState, upload_id: Uuid) -> Result<UploadDto, ApiError> {
    let upload = repo::get_upload(&state.db, upload_id)
        .await?
        .ok_or_else(|| ApiError::not_found("upload not found"))?;
    Ok(to_upload_dto(upload))
}

pub async fn upload_bytes(
    state: &AppState,
    upload_id: Uuid,
    bytes: Bytes,
) -> Result<UploadDto, ApiError> {
    if !state.storage.supports_binary_upload() {
        return Err(ApiError::bad_request(
            "binary upload endpoint is available only for local storage driver",
        ));
    }

    if bytes.is_empty() {
        return Err(ApiError::bad_request("request body is empty"));
    }

    let body_size = u64::try_from(bytes.len())
        .map_err(|_| ApiError::bad_request("invalid upload body size"))?;

    if body_size > state.config.upload.max_upload_bytes {
        return Err(ApiError::bad_request(format!(
            "upload exceeds max size of {} MB",
            state.config.upload.max_upload_mb
        )));
    }

    let upload = repo::get_upload(&state.db, upload_id)
        .await?
        .ok_or_else(|| ApiError::not_found("upload not found"))?;

    if body_size > u64::try_from(upload.size_bytes).unwrap_or(u64::MAX) {
        return Err(ApiError::bad_request(
            "uploaded bytes exceed declared size_bytes",
        ));
    }

    state
        .storage
        .write_bytes(&upload.storage_key, bytes.as_ref(), &upload.mime)
        .await?;

    let updated = repo::mark_upload_uploaded(&state.db, upload_id).await?;
    Ok(to_upload_dto(updated))
}

pub async fn create_video_session(
    state: &AppState,
    payload: CreateVideoSessionRequest,
) -> Result<VideoSessionDto, ApiError> {
    let session = repo::create_video_session(&state.db, payload.title, payload.metadata).await?;
    Ok(to_video_session_dto(session))
}

pub async fn get_video_session(
    state: &AppState,
    session_id: Uuid,
) -> Result<VideoSessionDto, ApiError> {
    let session = repo::get_video_session(&state.db, session_id)
        .await?
        .ok_or_else(|| ApiError::not_found("video session not found"))?;

    Ok(to_video_session_dto(session))
}

fn to_upload_dto(upload: MediaUpload) -> UploadDto {
    UploadDto {
        id: upload.id,
        kind: upload.kind,
        status: upload.status,
        filename: upload.original_filename,
        mime: upload.mime,
        size_bytes: upload.size_bytes,
        storage_driver: upload.storage_driver,
        storage_key: upload.storage_key,
        upload_url: upload.upload_url,
        metadata: upload.metadata,
        initiated_at: time::format_rfc3339(upload.initiated_at),
        uploaded_at: upload.uploaded_at.map(time::format_rfc3339),
    }
}

fn to_video_session_dto(session: MediaVideoSession) -> VideoSessionDto {
    VideoSessionDto {
        id: session.id,
        title: session.title,
        status: session.status,
        provider: session.provider,
        recording_upload_id: session.recording_upload_id,
        metadata: session.metadata,
        created_at: time::format_rfc3339(session.created_at),
        updated_at: time::format_rfc3339(session.updated_at),
    }
}
