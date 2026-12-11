use anyhow::{bail, Context};
use config::Config;
use secrecy::SecretString;

const DEFAULT_CORS_ALLOWLIST: &str = "https://robotzacademy.test:8450,https://academy.robotzacademy.test:8450,https://builder.robotzacademy.test:8450,https://investor.robotzacademy.test:8450,https://admin.robotzacademy.test:8450";
const DEFAULT_UPLOAD_MIME_ALLOWLIST: &str =
    "video/mp4,video/webm,image/jpeg,image/png,application/pdf";

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub environment: String,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub cors: CorsConfig,
    pub auth: AuthConfig,
    pub storage: StorageConfig,
    pub upload: UploadConfig,
    pub observability: ObservabilityConfig,
    pub rate_limit: RateLimitConfig,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub public_base_url: String,
}

impl ServerConfig {
    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: SecretString,
    pub max_connections: u32,
    pub auto_migrate: bool,
}

#[derive(Debug, Clone)]
pub struct CorsConfig {
    pub allowlist: Vec<String>,
    pub allow_credentials: bool,
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: SecretString,
    pub admin_api_token: Option<SecretString>,
}

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub driver: StorageDriver,
    pub local_root: String,
    pub s3: Option<S3Config>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageDriver {
    Local,
    S3,
}

#[derive(Debug, Clone)]
pub struct S3Config {
    pub bucket: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: SecretString,
}

#[derive(Debug, Clone)]
pub struct UploadConfig {
    pub max_upload_mb: u64,
    pub max_upload_bytes: u64,
    pub allowed_mime: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ObservabilityConfig {
    pub rust_log: String,
}

#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub enabled: bool,
    pub requests_per_second: u64,
    pub burst: u32,
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        let cfg = Config::builder()
            .add_source(config::Environment::default())
            .build()
            .context("failed building env config")?;

        let host = get_string_with_default(&cfg, "API_HOST", "0.0.0.0");
        let port = get_u16_with_default(&cfg, "API_PORT", 9100)?;
        let public_base_url =
            get_string_with_default(&cfg, "PUBLIC_BASE_URL", &format!("http://{host}:{port}"));

        let cors_allowlist = parse_csv(&get_string_with_default(
            &cfg,
            "CORS_ALLOWLIST",
            DEFAULT_CORS_ALLOWLIST,
        ));

        if cors_allowlist.is_empty() {
            bail!("CORS_ALLOWLIST cannot be empty");
        }

        let max_upload_mb = get_u64_with_default(&cfg, "MAX_UPLOAD_MB", 200)?;
        let allowed_mime = parse_csv(&get_string_with_default(
            &cfg,
            "UPLOAD_ALLOWED_MIME",
            DEFAULT_UPLOAD_MIME_ALLOWLIST,
        ));

        if allowed_mime.is_empty() {
            bail!("UPLOAD_ALLOWED_MIME cannot be empty");
        }

        let driver_raw = get_string_with_default(&cfg, "STORAGE_DRIVER", "local");
        let driver = match driver_raw.to_ascii_lowercase().as_str() {
            "local" => StorageDriver::Local,
            "s3" => StorageDriver::S3,
            _ => bail!("STORAGE_DRIVER must be either 'local' or 's3'"),
        };

        let s3_config = match driver {
            StorageDriver::S3 => Some(S3Config {
                bucket: required_string(&cfg, "S3_BUCKET")?,
                region: required_string(&cfg, "S3_REGION")?,
                access_key_id: required_string(&cfg, "S3_ACCESS_KEY_ID")?,
                secret_access_key: SecretString::new(
                    required_string(&cfg, "S3_SECRET_ACCESS_KEY")?.into(),
                ),
            }),
            StorageDriver::Local => None,
        };

        Ok(Self {
            environment: get_string_with_default(&cfg, "APP_ENV", "development"),
            server: ServerConfig {
                host,
                port,
                public_base_url,
            },
            database: DatabaseConfig {
                url: SecretString::new(required_string(&cfg, "DATABASE_URL")?.into()),
                max_connections: get_u32_with_default(&cfg, "DB_MAX_CONNECTIONS", 20)?,
                auto_migrate: get_bool_with_default(&cfg, "DB_AUTO_MIGRATE", false),
            },
            cors: CorsConfig {
                allowlist: cors_allowlist,
                allow_credentials: get_bool_with_default(&cfg, "CORS_ALLOW_CREDENTIALS", true),
            },
            auth: AuthConfig {
                jwt_secret: SecretString::new(required_string(&cfg, "JWT_SECRET")?.into()),
                admin_api_token: optional_string(&cfg, "ADMIN_API_TOKEN")
                    .map(|value| SecretString::new(value.into())),
            },
            storage: StorageConfig {
                driver,
                local_root: get_string_with_default(&cfg, "STORAGE_LOCAL_ROOT", "./storage-data"),
                s3: s3_config,
            },
            upload: UploadConfig {
                max_upload_mb,
                max_upload_bytes: max_upload_mb * 1024 * 1024,
                allowed_mime,
            },
            observability: ObservabilityConfig {
                rust_log: get_string_with_default(&cfg, "RUST_LOG", "info"),
            },
            rate_limit: RateLimitConfig {
                enabled: get_bool_with_default(&cfg, "RATE_LIMIT_ENABLED", false),
                requests_per_second: get_u64_with_default(&cfg, "RATE_LIMIT_RPS", 30)?,
                burst: get_u32_with_default(&cfg, "RATE_LIMIT_BURST", 60)?,
            },
        })
    }
}

fn required_string(cfg: &Config, key: &str) -> anyhow::Result<String> {
    cfg.get_string(key)
        .with_context(|| format!("missing required env var: {key}"))
}

fn optional_string(cfg: &Config, key: &str) -> Option<String> {
    cfg.get_string(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn get_string_with_default(cfg: &Config, key: &str, default: &str) -> String {
    cfg.get_string(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default.to_owned())
}

fn get_bool_with_default(cfg: &Config, key: &str, default: bool) -> bool {
    cfg.get_bool(key).unwrap_or(default)
}

fn get_u16_with_default(cfg: &Config, key: &str, default: u16) -> anyhow::Result<u16> {
    let value = cfg.get_int(key).unwrap_or(i64::from(default));
    u16::try_from(value).with_context(|| format!("{key} must be a valid u16"))
}

fn get_u32_with_default(cfg: &Config, key: &str, default: u32) -> anyhow::Result<u32> {
    let value = cfg.get_int(key).unwrap_or(i64::from(default));
    u32::try_from(value).with_context(|| format!("{key} must be a valid u32"))
}

fn get_u64_with_default(cfg: &Config, key: &str, default: u64) -> anyhow::Result<u64> {
    let value = cfg
        .get_int(key)
        .unwrap_or(i64::try_from(default).unwrap_or(0));
    u64::try_from(value).with_context(|| format!("{key} must be a valid u64"))
}

fn parse_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_csv;

    #[test]
    fn parse_csv_works() {
        let values = parse_csv("a, b,, c ");
        assert_eq!(values, vec!["a", "b", "c"]);
    }
}
