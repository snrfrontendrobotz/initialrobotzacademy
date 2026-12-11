use axum::{
    extract::{Request, State},
    http::{header, HeaderMap},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};

use crate::{error::ApiError, middleware::request_id, server::state::AppState};

#[derive(Debug, Clone)]
pub struct AdminPrincipal {
    pub actor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub exp: usize,
    pub role: Option<String>,
}

pub async fn require_admin_api_token(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let request_id = request_id::request_id_from_request(&request);

    let provided_token = extract_admin_token(request.headers());
    let expected_token = state
        .config
        .auth
        .admin_api_token
        .as_ref()
        .map(ExposeSecret::expose_secret);

    match (provided_token.as_deref(), expected_token) {
        (Some(provided), Some(expected)) if provided == expected => {
            request.extensions_mut().insert(AdminPrincipal {
                actor: "bootstrap-admin".to_owned(),
            });
            Ok(next.run(request).await)
        }
        (None, _) => {
            Err(ApiError::unauthorized("missing admin token").with_optional_request_id(request_id))
        }
        _ => Err(ApiError::forbidden("invalid admin token").with_optional_request_id(request_id)),
    }
}

fn extract_admin_token(headers: &HeaderMap) -> Option<String> {
    if let Some(token) = headers
        .get("x-admin-token")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(token.to_owned());
    }

    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(extract_bearer)
}

fn extract_bearer(raw: &str) -> Option<String> {
    let (scheme, token) = raw.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty() {
        return Some(token.trim().to_owned());
    }
    None
}

#[allow(dead_code)]
pub fn decode_jwt(token: &str, secret: &secrecy::SecretString) -> Result<JwtClaims, ApiError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(secret.expose_secret().as_bytes()),
        &validation,
    )
    .map(|token_data| token_data.claims)
    .map_err(|_| ApiError::unauthorized("invalid auth token"))
}
