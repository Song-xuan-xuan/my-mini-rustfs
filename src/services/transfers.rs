use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::{transfer_download, transfer_sync, transfer_upload};
use aws_sdk_s3::Client as S3Client;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TransferResult {
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct UploadDirSummary {
    pub success_count: usize,
    pub fail_count: usize,
}

impl UploadDirSummary {
    pub fn record_result(&mut self, is_success: bool) {
        if is_success {
            self.success_count += 1;
        } else {
            self.fail_count += 1;
        }
    }

    pub fn ensure_all_uploaded(&self) -> Result<(), FsError> {
        if self.fail_count == 0 {
            return Ok(());
        }

        Err(FsError::Other(format!(
            "目录上传部分失败：成功 {} 个，失败 {} 个",
            self.success_count, self.fail_count
        )))
    }
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct SyncSummary {
    pub uploaded_count: usize,
    pub skipped_count: usize,
    pub failed_count: usize,
}

impl SyncSummary {
    pub fn ensure_all_synced(&self) -> Result<(), FsError> {
        if self.failed_count == 0 {
            return Ok(());
        }

        Err(FsError::SyncFailed(format!(
            "目录同步部分失败：上传 {} 个，跳过 {} 个，失败 {} 个",
            self.uploaded_count, self.skipped_count, self.failed_count
        )))
    }
}

pub fn resolve_object_name(local_path: &str, object_name: Option<&str>) -> Result<String, FsError> {
    if let Some(object_name) = object_name {
        return Ok(object_name.to_string());
    }

    Path::new(local_path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(String::from)
        .ok_or_else(|| FsError::InvalidObjectName(format!("无法从路径推断对象名: {local_path}")))
}

pub async fn upload_file(
    client: &S3Client,
    config: &FsConfig,
    local_path: &str,
    object_name: &str,
) -> Result<TransferResult, FsError> {
    transfer_upload::upload_file(client, config, local_path, object_name).await
}

pub async fn download_to_path(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    local_path: &str,
) -> Result<TransferResult, FsError> {
    transfer_download::download_to_path(client, config, object_name, local_path).await
}

pub async fn upload_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<UploadDirSummary, FsError> {
    transfer_upload::upload_dir(client, config, local_dir, prefix).await
}

pub async fn sync_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<SyncSummary, FsError> {
    transfer_sync::sync_dir(client, config, local_dir, prefix).await
}

pub fn should_upload(local_hash: &str, remote_hash: Option<&str>) -> bool {
    transfer_sync::should_upload(local_hash, remote_hash)
}

#[cfg(test)]
mod tests {
    use super::{SyncSummary, UploadDirSummary};

    #[test]
    fn upload_dir_summary_reports_partial_failure() {
        let summary = UploadDirSummary {
            success_count: 1,
            fail_count: 1,
        };

        let err = summary
            .ensure_all_uploaded()
            .expect_err("partial failure should be reported");

        assert_eq!("目录上传部分失败：成功 1 个，失败 1 个", err.to_string());
    }

    #[test]
    fn sync_summary_reports_partial_failure() {
        let summary = SyncSummary {
            uploaded_count: 1,
            skipped_count: 2,
            failed_count: 1,
        };

        let err = summary
            .ensure_all_synced()
            .expect_err("partial failure should be reported");

        assert_eq!(
            "同步失败: 目录同步部分失败：上传 1 个，跳过 2 个，失败 1 个",
            err.to_string()
        );
    }
}
