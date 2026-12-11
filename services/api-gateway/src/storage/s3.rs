use std::{collections::HashMap, time::Duration};

use async_trait::async_trait;
use aws_config::{defaults, BehaviorVersion, Region};
use aws_credential_types::Credentials;
use aws_sdk_s3::{
    presigning::PresigningConfig, primitives::ByteStream, types::ServerSideEncryption, Client,
};
use secrecy::ExposeSecret;
use time::OffsetDateTime;

use crate::{
    config::S3Config,
    error::ApiError,
    storage::{PrepareUploadInput, PreparedUpload, Storage},
};

#[derive(Debug, Clone)]
pub struct S3Storage {
    client: Client,
    bucket: String,
}

impl S3Storage {
    pub async fn new(config: &S3Config) -> anyhow::Result<Self> {
        let credentials = Credentials::new(
            config.access_key_id.clone(),
            config.secret_access_key.expose_secret().to_owned(),
            None,
            None,
            "robotzacademy-config",
        );

        let shared_config = defaults(BehaviorVersion::latest())
            .region(Region::new(config.region.clone()))
            .credentials_provider(credentials)
            .load()
            .await;

        let client = Client::new(&shared_config);
        Ok(Self {
            client,
            bucket: config.bucket.clone(),
        })
    }
}

#[async_trait]
impl Storage for S3Storage {
    async fn prepare_upload(&self, input: PrepareUploadInput) -> Result<PreparedUpload, ApiError> {
        let presigning = PresigningConfig::expires_in(Duration::from_secs(15 * 60))
            .map_err(|_| ApiError::internal("failed to build S3 presign config"))?;

        let presigned_request = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(&input.storage_key)
            .content_type(input.mime)
            .content_length(input.size_bytes)
            .server_side_encryption(ServerSideEncryption::Aes256)
            .presigned(presigning)
            .await
            .map_err(|error| {
                tracing::error!(error = ?error, "failed to presign S3 upload URL");
                ApiError::internal("failed to initialize upload")
            })?;

        let headers = presigned_request
            .headers()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect::<HashMap<_, _>>();

        Ok(PreparedUpload {
            upload_url: Some(presigned_request.uri().to_string()),
            method: "PUT".to_owned(),
            headers,
            expires_at: Some(OffsetDateTime::now_utc() + time::Duration::minutes(15)),
            storage_key: input.storage_key,
        })
    }

    async fn write_bytes(
        &self,
        storage_key: &str,
        bytes: &[u8],
        mime: &str,
    ) -> Result<(), ApiError> {
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(storage_key)
            .content_type(mime)
            .server_side_encryption(ServerSideEncryption::Aes256)
            .body(ByteStream::from(bytes.to_vec()))
            .send()
            .await
            .map_err(|error| {
                tracing::error!(error = ?error, "failed to upload bytes to s3");
                ApiError::internal("failed to persist upload bytes")
            })?;

        Ok(())
    }

    async fn object_exists(&self, storage_key: &str) -> Result<bool, ApiError> {
        match self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(storage_key)
            .send()
            .await
        {
            Ok(_) => Ok(true),
            Err(error) => {
                let message = error.to_string();
                if message.contains("NotFound") || message.contains("404") {
                    return Ok(false);
                }

                tracing::error!(error = ?error, "failed to check s3 object existence");
                Err(ApiError::internal("failed to verify upload state"))
            }
        }
    }

    fn driver_name(&self) -> &'static str {
        "s3"
    }

    fn supports_binary_upload(&self) -> bool {
        false
    }
}
