use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct MediaUpload {
    pub id: Uuid,
    pub owner_user_id: Option<Uuid>,
    pub kind: String,
    pub status: String,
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
    pub initiated_at: OffsetDateTime,
    pub uploaded_at: Option<OffsetDateTime>,
    pub failed_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct MediaVideoSession {
    pub id: Uuid,
    pub owner_user_id: Option<Uuid>,
    pub title: Option<String>,
    pub status: String,
    pub provider: String,
    pub external_room_id: Option<String>,
    pub recording_upload_id: Option<Uuid>,
    pub metadata: serde_json::Value,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
