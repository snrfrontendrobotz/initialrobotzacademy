use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

use ::time::Duration;
use async_trait::async_trait;

use crate::{
    error::ApiError,
    storage::{PrepareUploadInput, PreparedUpload, Storage},
    util::time,
};

#[derive(Debug, Clone)]
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    pub fn new(root: String) -> Self {
        Self {
            root: PathBuf::from(root),
        }
    }

    fn resolve_path(&self, storage_key: &str) -> Result<PathBuf, ApiError> {
        let relative = Path::new(storage_key);

        if relative.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        }) {
            return Err(ApiError::bad_request("invalid storage key"));
        }

        Ok(self.root.join(relative))
    }
}

#[async_trait]
impl Storage for LocalStorage {
    async fn prepare_upload(&self, input: PrepareUploadInput) -> Result<PreparedUpload, ApiError> {
        Ok(PreparedUpload {
            upload_url: None,
            method: "POST".to_owned(),
            headers: HashMap::new(),
            expires_at: Some(time::now_utc() + Duration::minutes(15)),
            storage_key: input.storage_key,
        })
    }

    async fn write_bytes(
        &self,
        storage_key: &str,
        bytes: &[u8],
        _mime: &str,
    ) -> Result<(), ApiError> {
        let path = self.resolve_path(storage_key)?;

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|error| {
                tracing::error!(error = ?error, "failed to create local storage directory");
                ApiError::internal("failed to initialize local storage directory")
            })?;
        }

        tokio::fs::write(path, bytes).await.map_err(|error| {
            tracing::error!(error = ?error, "failed to write local upload bytes");
            ApiError::internal("failed to persist upload bytes")
        })
    }

    async fn object_exists(&self, storage_key: &str) -> Result<bool, ApiError> {
        let path = self.resolve_path(storage_key)?;
        Ok(tokio::fs::metadata(path).await.is_ok())
    }

    fn driver_name(&self) -> &'static str {
        "local"
    }

    fn supports_binary_upload(&self) -> bool {
        true
    }
}
