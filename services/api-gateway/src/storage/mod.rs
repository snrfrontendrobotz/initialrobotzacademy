pub mod local;
pub mod s3;

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    config::{AppConfig, StorageDriver},
    error::ApiError,
};

#[derive(Debug, Clone)]
pub struct PrepareUploadInput {
    pub upload_id: Uuid,
    pub storage_key: String,
    pub mime: String,
    pub size_bytes: i64,
}

#[derive(Debug, Clone)]
pub struct PreparedUpload {
    pub upload_url: Option<String>,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub expires_at: Option<OffsetDateTime>,
    pub storage_key: String,
}

#[async_trait]
pub trait Storage: Send + Sync {
    async fn prepare_upload(&self, input: PrepareUploadInput) -> Result<PreparedUpload, ApiError>;

    async fn write_bytes(
        &self,
        storage_key: &str,
        bytes: &[u8],
        mime: &str,
    ) -> Result<(), ApiError>;

    async fn object_exists(&self, storage_key: &str) -> Result<bool, ApiError>;

    fn driver_name(&self) -> &'static str;

    fn supports_binary_upload(&self) -> bool;
}

pub async fn build_storage(config: &AppConfig) -> anyhow::Result<Arc<dyn Storage>> {
    match config.storage.driver {
        StorageDriver::Local => Ok(Arc::new(local::LocalStorage::new(
            config.storage.local_root.clone(),
        ))),
        StorageDriver::S3 => {
            let s3_config = config
                .storage
                .s3
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("S3 config missing while STORAGE_DRIVER=s3"))?;
            Ok(Arc::new(s3::S3Storage::new(s3_config).await?))
        }
    }
}
