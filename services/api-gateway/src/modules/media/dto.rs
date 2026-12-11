use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UploadKind {
    Video,
    Image,
    Doc,
}

impl UploadKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Image => "image",
            Self::Doc => "doc",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct InitUploadRequest {
    #[validate(length(min = 1, max = 255))]
    pub filename: String,
    #[validate(length(min = 3, max = 128))]
    pub mime: String,
    #[validate(range(min = 1))]
    pub size_bytes: i64,
    pub kind: UploadKind,
    #[validate(length(min = 8, max = 256))]
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InitUploadResponse {
    pub upload_id: Uuid,
    pub upload_url: String,
    pub method: String,
    pub headers: std::collections::HashMap<String, String>,
    pub expires_at: Option<String>,
    pub storage_key: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct FinalizeUploadRequest {
    pub upload_id: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct UploadResponse {
    pub upload: UploadDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct UploadDto {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub filename: String,
    pub mime: String,
    pub size_bytes: i64,
    pub storage_driver: String,
    pub storage_key: String,
    pub upload_url: Option<String>,
    pub metadata: serde_json::Value,
    pub initiated_at: String,
    pub uploaded_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateVideoSessionRequest {
    #[validate(length(min = 1, max = 160))]
    pub title: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VideoSessionResponse {
    pub video_session: VideoSessionDto,
}

#[derive(Debug, Clone, Serialize)]
pub struct VideoSessionDto {
    pub id: Uuid,
    pub title: Option<String>,
    pub status: String,
    pub provider: String,
    pub recording_upload_id: Option<Uuid>,
    pub metadata: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}
