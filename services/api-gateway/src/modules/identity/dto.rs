use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use super::models::IdentityUser;

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(min = 6, max = 128))]
    pub wallet: Option<String>,
    #[validate(length(min = 1, max = 120))]
    pub name: Option<String>,
    #[validate(length(min = 8, max = 128))]
    pub password: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 1))]
    pub identifier: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicUser {
    pub id: Uuid,
    pub email: Option<String>,
    pub wallet: Option<String>,
    pub name: Option<String>,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateUserResponse {
    pub user: PublicUser,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AdminUpdateRobotzPayConfigRequest {
    #[validate(url)]
    pub base_url: String,
    #[validate(length(min = 8, max = 512))]
    pub api_key: String,
    #[validate(length(min = 8, max = 512))]
    pub webhook_secret: Option<String>,
    #[validate(length(min = 1, max = 128))]
    pub merchant_id: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RobotzPayConfigResponse {
    pub id: Uuid,
    pub is_active: bool,
    pub provider_name: String,
    pub base_url: String,
    pub api_key_mask: String,
    pub webhook_configured: bool,
    pub merchant_id: Option<String>,
    pub metadata: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiwsNonceResponse {
    pub id: Uuid,
    pub nonce: String,
}

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct SiwsVerifyRequest {
    #[validate(length(min = 8))]
    pub nonce: String,
    #[validate(length(min = 8))]
    pub signature: String,
    #[validate(length(min = 1, max = 256))]
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiwsVerifyResponse {
    pub success: bool,
}

impl From<IdentityUser> for PublicUser {
    fn from(value: IdentityUser) -> Self {
        Self {
            id: value.id,
            email: value.email,
            wallet: value.wallet,
            name: value.name,
            role: value.role,
        }
    }
}
