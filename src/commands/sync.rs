use super::upload;
use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{
    build_object_key, calculate_file_hash, collect_files_recursively, retry_operation,
};
use aws_sdk_s3::Client as S3Client;
use std::path::Path;
use tracing::warn;

pub(super) async fn sync_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<(), FsError> {
    let dir = Path::new(local_dir);
    if !dir.is_dir() {
        return Err(FsError::FileNotFound(local_dir.to_string()));
    }

    let mut summary = SyncSummary::default();
    for path in collect_files_recursively(dir).await? {
        match sync_file(client, config, dir, &path, prefix).await {
            Ok(SyncAction::Uploaded) => summary.uploaded_count += 1,
            Ok(SyncAction::Skipped) => summary.skipped_count += 1,
            Err(err) => {
                summary.failed_count += 1;
                warn!("同步 {} 失败: {}", path.display(), err);
            }
        }
    }

    summary.finish()
}

pub(super) fn should_upload(local_hash: &str, remote_hash: Option<&str>) -> bool {
    remote_hash != Some(local_hash)
}

async fn sync_file(
    client: &S3Client,
    config: &FsConfig,
    dir: &Path,
    path: &Path,
    prefix: &str,
) -> Result<SyncAction, FsError> {
    let object_name = build_object_key(dir, path, prefix)?;
    let local_hash = calculate_file_hash(path).await?;
    let remote_hash = remote_hash(client, config, &object_name).await?;

    if !should_upload(&local_hash, remote_hash.as_deref()) {
        return Ok(SyncAction::Skipped);
    }

    let local_path = path_to_str(path)?;
    upload::upload_file(client, config, local_path, &object_name).await?;
    Ok(SyncAction::Uploaded)
}

async fn remote_hash(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<Option<String>, FsError> {
    let response = retry_operation("查询远程对象", || async {
        client
            .head_object()
            .bucket(&config.bucket)
            .key(object_name)
            .send()
            .await
            .map_err(|e| FsError::SyncFailed(format!("查询远程对象失败: {e}")))
    })
    .await;

    match response {
        Ok(response) => Ok(response
            .metadata()
            .and_then(|metadata| metadata.get("hash"))
            .cloned()),
        Err(err) => {
            warn!("无法查询远程对象 {}，将尝试上传: {}", object_name, err);
            Ok(None)
        }
    }
}

fn path_to_str(path: &Path) -> Result<&str, FsError> {
    path.to_str()
        .ok_or_else(|| FsError::InvalidPath(format!("本地路径不是有效 UTF-8: {}", path.display())))
}

enum SyncAction {
    Uploaded,
    Skipped,
}

#[derive(Default)]
struct SyncSummary {
    uploaded_count: usize,
    skipped_count: usize,
    failed_count: usize,
}

impl SyncSummary {
    fn finish(&self) -> Result<(), FsError> {
        println!(
            "同步完成：上传 {} 个，跳过 {} 个，失败 {} 个",
            self.uploaded_count, self.skipped_count, self.failed_count
        );

        if self.failed_count == 0 {
            return Ok(());
        }

        Err(FsError::SyncFailed(format!(
            "目录同步部分失败：上传 {} 个，跳过 {} 个，失败 {} 个",
            self.uploaded_count, self.skipped_count, self.failed_count
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::should_upload;

    #[test]
    fn uploads_when_remote_hash_is_missing() {
        assert!(should_upload("local-hash", None));
    }

    #[test]
    fn uploads_when_remote_hash_differs() {
        assert!(should_upload("local-hash", Some("remote-hash")));
    }

    #[test]
    fn skips_when_remote_hash_matches() {
        assert!(!should_upload("same-hash", Some("same-hash")));
    }
}
