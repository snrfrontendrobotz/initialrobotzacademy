use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use rand::{distributions::Alphanumeric, Rng};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::ApiError,
    modules::identity::{
        dto::{
            AdminUpdateRobotzPayConfigRequest, CreateUserRequest, PublicUser,
            RobotzPayConfigResponse, SiwsNonceResponse,
        },
        repo,
    },
    util::time,
};

pub async fn create_user(
    pool: &PgPool,
    payload: CreateUserRequest,
) -> Result<PublicUser, ApiError> {
    if payload.email.is_none() && payload.wallet.is_none() {
        return Err(ApiError::bad_request(
            "either email or wallet must be provided",
        ));
    }

    let password_hash = hash_password(&payload.password)?;

    let user = repo::insert_user(
        pool,
        repo::NewIdentityUser {
            email: payload.email,
            wallet: payload.wallet,
            name: payload.name,
            password_hash,
        },
    )
    .await?;

    Ok(user.into())
}

pub async fn get_active_robotzpay_config(
    pool: &PgPool,
) -> Result<RobotzPayConfigResponse, ApiError> {
    let config = repo::get_active_robotzpay_config(pool)
        .await?
        .ok_or_else(|| ApiError::not_found("active robotzpay config not found"))?;

    Ok(RobotzPayConfigResponse {
        id: config.id,
        is_active: config.is_active,
        provider_name: config.provider_name,
        base_url: config.base_url,
        api_key_mask: mask_secret(&config.api_key),
        webhook_configured: config
            .webhook_secret
            .as_ref()
            .map(|value| !value.is_empty())
            .unwrap_or(false),
        merchant_id: config.merchant_id,
        metadata: config.metadata,
        created_at: time::format_rfc3339(config.created_at),
        updated_at: time::format_rfc3339(config.updated_at),
    })
}

pub async fn update_robotzpay_config(
    pool: &PgPool,
    payload: &AdminUpdateRobotzPayConfigRequest,
) -> Result<RobotzPayConfigResponse, ApiError> {
    let config = repo::upsert_robotzpay_config(pool, payload).await?;

    Ok(RobotzPayConfigResponse {
        id: config.id,
        is_active: config.is_active,
        provider_name: config.provider_name,
        base_url: config.base_url,
        api_key_mask: mask_secret(&config.api_key),
        webhook_configured: config
            .webhook_secret
            .as_ref()
            .map(|value| !value.is_empty())
            .unwrap_or(false),
        merchant_id: config.merchant_id,
        metadata: config.metadata,
        created_at: time::format_rfc3339(config.created_at),
        updated_at: time::format_rfc3339(config.updated_at),
    })
}

pub fn generate_siws_nonce() -> SiwsNonceResponse {
    let nonce = rand::thread_rng()
        .sample_iter(Alphanumeric)
        .take(32)
        .map(char::from)
        .collect::<String>();

    SiwsNonceResponse {
        id: Uuid::new_v4(),
        nonce,
    }
}

fn hash_password(password: &str) -> Result<String, ApiError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| ApiError::internal("failed to hash password"))
}

fn mask_secret(secret: &str) -> String {
    if secret.len() < 8 {
        return "********".to_owned();
    }

    let prefix = &secret[..4];
    let suffix = &secret[secret.len().saturating_sub(4)..];
    format!("{prefix}****{suffix}")
}
