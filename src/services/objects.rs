use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::object_browser::{self, ObjectBrowser};
use crate::utils::retry_operation;
use aws_sdk_s3::Client as S3Client;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObjectInfo {
    pub key: String,
    pub size: i64,
    pub e_tag: String,
    pub last_modified: String,
    pub sha256: String,
}

impl ObjectInfo {
    pub fn new(
        key: &str,
        size: i64,
        e_tag: Option<&str>,
        last_modified: Option<&str>,
        sha256: Option<&str>,
    ) -> Self {
        Self {
            key: key.to_string(),
            size,
            e_tag: e_tag.unwrap_or_default().to_string(),
            last_modified: last_modified.unwrap_or_default().to_string(),
            sha256: sha256.unwrap_or_default().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ObjectDetail {
    pub key: String,
    pub bucket: String,
    pub size: i64,
    pub e_tag: String,
    pub last_modified: String,
    pub sha256: String,
}

pub async fn list_objects(
    client: &S3Client,
    config: &FsConfig,
    prefix: Option<&str>,
) -> Result<Vec<ObjectInfo>, FsError> {
    let response = retry_operation("列出文件", || async {
        let mut request = client.list_objects_v2().bucket(&config.bucket);
        if let Some(prefix) = prefix {
            request = request.prefix(prefix);
        }

        request
            .send()
            .await
            .map_err(|e| FsError::ListFailed(format!("{e:?}")))
    })
    .await?;

    Ok(response
        .contents()
        .iter()
        .map(|obj| {
            let last_modified = obj.last_modified().map(|time| time.to_string());
            ObjectInfo::new(
                obj.key().unwrap_or_default(),
                obj.size().unwrap_or_default(),
                obj.e_tag(),
                last_modified.as_deref(),
                None,
            )
        })
        .collect())
}

pub async fn browse_objects(
    client: &S3Client,
    config: &FsConfig,
    prefix: Option<&str>,
) -> Result<ObjectBrowser, FsError> {
    let prefix = object_browser::normalize_directory_prefix(prefix.unwrap_or_default());
    let objects = list_objects(
        client,
        config,
        if prefix.is_empty() {
            None
        } else {
            Some(&prefix)
        },
    )
    .await?;

    Ok(object_browser::build_browser_view(&prefix, objects))
}

pub async fn stat_object(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<ObjectDetail, FsError> {
    let response = client
        .head_object()
        .bucket(&config.bucket)
        .key(object_name)
        .send()
        .await
        .map_err(|e| FsError::StatFailed(e.to_string()))?;

    Ok(ObjectDetail {
        key: object_name.to_string(),
        bucket: config.bucket.clone(),
        size: response.content_length().unwrap_or_default(),
        e_tag: response.e_tag().unwrap_or_default().to_string(),
        last_modified: response
            .last_modified()
            .map(|time| time.to_string())
            .unwrap_or_else(|| "-".to_string()),
        sha256: response
            .metadata()
            .and_then(|metadata| metadata.get("hash"))
            .cloned()
            .unwrap_or_default(),
    })
}

pub async fn delete_object(client: &S3Client, config: &FsConfig, key: &str) -> Result<(), FsError> {
    client
        .delete_object()
        .bucket(&config.bucket)
        .key(key)
        .send()
        .await
        .map_err(|e| FsError::DeleteFailed(e.to_string()))?;

    Ok(())
}

pub async fn copy_object(
    client: &S3Client,
    config: &FsConfig,
    source_key: &str,
    dest_key: &str,
) -> Result<(), FsError> {
    client
        .copy_object()
        .bucket(&config.bucket)
        .copy_source(build_copy_source(&config.bucket, source_key))
        .key(dest_key)
        .send()
        .await
        .map_err(|e| FsError::CopyFailed(e.to_string()))?;

    Ok(())
}

pub async fn move_object(
    client: &S3Client,
    config: &FsConfig,
    source_key: &str,
    dest_key: &str,
) -> Result<(), FsError> {
    copy_object(client, config, source_key, dest_key).await?;
    delete_object(client, config, source_key).await
}

fn build_copy_source(bucket: &str, key: &str) -> String {
    format!("{bucket}/{key}")
}

#[cfg(test)]
mod tests {
    use super::{ObjectInfo, build_copy_source};

    #[test]
    fn object_info_keeps_missing_metadata_empty() {
        let info = ObjectInfo::new("hello.txt", 13, Some("\"etag\""), None, None);

        assert_eq!("hello.txt", info.key);
        assert_eq!(13, info.size);
        assert_eq!("\"etag\"", info.e_tag);
        assert_eq!("", info.last_modified);
        assert_eq!("", info.sha256);
    }

    #[test]
    fn copy_source_uses_bucket_and_key() {
        assert_eq!(
            "demo-bucket/docs/a.txt",
            build_copy_source("demo-bucket", "docs/a.txt")
        );
    }
}
