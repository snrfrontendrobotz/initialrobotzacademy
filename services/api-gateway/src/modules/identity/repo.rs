use sqlx::{PgPool, Postgres, Transaction};

use crate::error::ApiError;

use super::{dto::AdminUpdateRobotzPayConfigRequest, models};

pub struct NewIdentityUser {
    pub email: Option<String>,
    pub wallet: Option<String>,
    pub name: Option<String>,
    pub password_hash: String,
}

pub async fn insert_user(
    pool: &PgPool,
    user: NewIdentityUser,
) -> Result<models::IdentityUser, ApiError> {
    sqlx::query_as::<_, models::IdentityUser>(
        r#"
        INSERT INTO identity_users (email, wallet, name, password_hash, role_id)
        VALUES (
          $1,
          $2,
          $3,
          $4,
          (SELECT id FROM identity_roles WHERE code = 'student' LIMIT 1)
        )
        RETURNING
          id,
          email,
          wallet,
          name,
          (SELECT code FROM identity_roles WHERE identity_roles.id = identity_users.role_id) AS role,
          created_at,
          updated_at
        "#,
    )
    .bind(user.email)
    .bind(user.wallet)
    .bind(user.name)
    .bind(user.password_hash)
    .fetch_one(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn get_active_robotzpay_config(
    pool: &PgPool,
) -> Result<Option<models::RobotzPayConfigRecord>, ApiError> {
    sqlx::query_as::<_, models::RobotzPayConfigRecord>(
        r#"
        SELECT
          id,
          is_active,
          provider_name,
          base_url,
          api_key,
          webhook_secret,
          merchant_id,
          metadata,
          created_at,
          updated_at
        FROM admin_robotzpay_config
        WHERE is_active = true
        ORDER BY updated_at DESC
        LIMIT 1
        "#,
    )
    .fetch_optional(pool)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))
}

pub async fn upsert_robotzpay_config(
    pool: &PgPool,
    payload: &AdminUpdateRobotzPayConfigRequest,
) -> Result<models::RobotzPayConfigRecord, ApiError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|error| ApiError::from_sqlx(&error))?;

    deactivate_current_robotzpay_config(&mut tx).await?;

    let metadata = payload
        .metadata
        .clone()
        .unwrap_or_else(|| serde_json::json!({}));

    let config = sqlx::query_as::<_, models::RobotzPayConfigRecord>(
        r#"
        INSERT INTO admin_robotzpay_config (
            is_active,
            provider_name,
            base_url,
            api_key,
            webhook_secret,
            merchant_id,
            metadata
        )
        VALUES (true, 'robotzpay', $1, $2, $3, $4, $5)
        RETURNING
            id,
            is_active,
            provider_name,
            base_url,
            api_key,
            webhook_secret,
            merchant_id,
            metadata,
            created_at,
            updated_at
        "#,
    )
    .bind(&payload.base_url)
    .bind(&payload.api_key)
    .bind(&payload.webhook_secret)
    .bind(&payload.merchant_id)
    .bind(&metadata)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))?;

    tx.commit()
        .await
        .map_err(|error| ApiError::from_sqlx(&error))?;

    Ok(config)
}

async fn deactivate_current_robotzpay_config(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), ApiError> {
    sqlx::query(
        r#"
        UPDATE admin_robotzpay_config
        SET is_active = false, updated_at = NOW()
        WHERE is_active = true
        "#,
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| ApiError::from_sqlx(&error))?;

    Ok(())
}
