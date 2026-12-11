use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ApiError;

use super::models::{MediaUpload, MediaVideoSession};

pub struct NewMediaUpload {
    pub id: Uuid,
    pub owner_user_id: Option<Uuid>,
    pub kind: String,
    pub original_filename: String,
    pub sanitized_filename: String,
    pub mime: String,
    pub size_bytes: i64,
    pub checksum: Option<String>,
    pub storage_driver: String,
    pub storage_key: String,
    pub storage_url: Option<String>,
    pub upload_url: Option<String>,
    pub metadata: serde_json::Value,
}

pub async fn insert_upload(pool: &PgPool, upload: NewMediaUpload) -> Result<MediaUpload, ApiError> {
    sqlx::query_as::<_, MediaUpload>(
        r#"
        INSERT INTO media_uploads (
            id,
            owner_user_id,
            kind,
            status,
            original_filename,
            sanitized_filename,
            mime,
            size_bytes,
            checksum,
            storage_driver,
            storage_key,
            storage_url,
            upload_url,
            metadata
        )
        VALUES (
            $1,
            $2,
            $3::media_upload_kind,
            'initiated'::media_upload_status,
            $4,
            $5,
            $6,
            $7,
            $8,
            $9,
            $10,
            $11,
            $12,
            $13
        )
        RETURNING
            id,
            owner_user_id,
            kind::text,
            status::text,
            original_filename,
            sanitized_filename,
            mime,
            size_bytes,
            checksum,
            storage_driver,
            storage_key,
            storage_url,
            upload_url,
            metadata,
            initiated_at,
            uploaded_at,
            failed_at,
            created_at,
            updated_at
        "#,
    )
    .bind(upload.id)
    .bind(upload.owner_user_id)
    .bind(upload.kind)
    .bind(upload.original_filename)
    .bind(upload.sanitized_filename)
    .bind(upload.mime)
    .bind(upload.size_bytes)
    .bind(upload.checksum)
    .bind(upload.storage_driver)
    .bind(upload.storage_key)
    .bind(upload.storage_url)
    .bind(upload.upload_url)
    .bind(upload.metadata)
    .fetch_one(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn get_upload(pool: &PgPool, upload_id: Uuid) -> Result<Option<MediaUpload>, ApiError> {
    sqlx::query_as::<_, MediaUpload>(
        r#"
        SELECT
            id,
            owner_user_id,
            kind::text,
            status::text,
            original_filename,
            sanitized_filename,
            mime,
            size_bytes,
            checksum,
            storage_driver,
            storage_key,
            storage_url,
            upload_url,
            metadata,
            initiated_at,
            uploaded_at,
            failed_at,
            created_at,
            updated_at
        FROM media_uploads
        WHERE id = $1
        "#,
    )
    .bind(upload_id)
    .fetch_optional(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn mark_upload_uploaded(pool: &PgPool, upload_id: Uuid) -> Result<MediaUpload, ApiError> {
    sqlx::query_as::<_, MediaUpload>(
        r#"
        UPDATE media_uploads
        SET
            status = 'uploaded'::media_upload_status,
            uploaded_at = COALESCE(uploaded_at, NOW()),
            updated_at = NOW()
        WHERE id = $1
        RETURNING
            id,
            owner_user_id,
            kind::text,
            status::text,
            original_filename,
            sanitized_filename,
            mime,
            size_bytes,
            checksum,
            storage_driver,
            storage_key,
            storage_url,
            upload_url,
            metadata,
            initiated_at,
            uploaded_at,
            failed_at,
            created_at,
            updated_at
        "#,
    )
    .bind(upload_id)
    .fetch_one(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn create_video_session(
    pool: &PgPool,
    title: Option<String>,
    metadata: Option<serde_json::Value>,
) -> Result<MediaVideoSession, ApiError> {
    sqlx::query_as::<_, MediaVideoSession>(
        r#"
        INSERT INTO media_video_sessions (
            title,
            status,
            provider,
            metadata
        )
        VALUES (
            $1,
            'created',
            'pending',
            $2
        )
        RETURNING
            id,
            owner_user_id,
            title,
            status,
            provider,
            external_room_id,
            recording_upload_id,
            metadata,
            created_at,
            updated_at
        "#,
    )
    .bind(title)
    .bind(metadata.unwrap_or_else(|| serde_json::json!({})))
    .fetch_one(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn get_video_session(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<MediaVideoSession>, ApiError> {
    sqlx::query_as::<_, MediaVideoSession>(
        r#"
        SELECT
            id,
            owner_user_id,
            title,
            status,
            provider,
            external_room_id,
            recording_upload_id,
            metadata,
            created_at,
            updated_at
        FROM media_video_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}
