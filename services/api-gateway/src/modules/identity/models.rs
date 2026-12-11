use serde::Serialize;
use sqlx::FromRow;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct IdentityUser {
    pub id: Uuid,
    pub email: Option<String>,
    pub wallet: Option<String>,
    pub name: Option<String>,
    pub role: String,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, FromRow)]
pub struct RobotzPayConfigRecord {
    pub id: Uuid,
    pub is_active: bool,
    pub provider_name: String,
    pub base_url: String,
    pub api_key: String,
    pub webhook_secret: Option<String>,
    pub merchant_id: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
