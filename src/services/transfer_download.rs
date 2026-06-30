use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers::TransferResult;
use crate::utils::{create_progress_bar, retry_operation, temp_download_path};
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::primitives::ByteStream;
use indicatif::ProgressBar;
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio::io::AsyncWriteExt;
use tracing::info;

pub(super) async fn download_to_path(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    local_path: &str,
) -> Result<TransferResult, FsError> {
    let response = retry_operation("下载对象", || async {
        client
            .get_object()
            .bucket(&config.bucket)
            .key(object_name)
            .send()
            .await
            .map_err(|e| FsError::DownloadFailed(e.to_string()))
    })
    .await?;

    let content_length = response.content_length();
    let metadata = response.metadata().cloned();
    write_download_response(
        response.body,
        content_length,
        metadata.as_ref(),
        object_name,
        local_path,
    )
    .await?;
    Ok(TransferResult {
        message: format!("下载完成：{} -> {}", object_name, local_path),
    })
}

async fn write_download_response(
    body: ByteStream,
    content_length: Option<i64>,
    metadata: Option<&std::collections::HashMap<String, String>>,
    object_name: &str,
    local_path: &str,
) -> Result<(), FsError> {
    let file_size = content_length.unwrap_or(0).max(0) as u64;
    let remote_hash = metadata
        .and_then(|m| m.get("hash"))
        .cloned()
        .unwrap_or_default();
    let pb = create_progress_bar(file_size);
    pb.set_message(format!("正在下载 {}", object_name));

    let target_path = Path::new(local_path);
    ensure_parent_dir(target_path).await?;
    let temp_path = temp_download_path(target_path);
    let local_hash = match write_body_to_temp_file(body, &temp_path, &pb).await {
        Ok(hash) => hash,
        Err(err) => {
            let _ = tokio::fs::remove_file(&temp_path).await;
            return Err(err);
        }
    };

    validate_download_hash(&remote_hash, &local_hash, &temp_path).await?;
    tokio::fs::rename(&temp_path, target_path).await?;
    pb.finish_with_message(format!("{} 下载完成", object_name));
    Ok(())
}

async fn write_body_to_temp_file(
    mut body: ByteStream,
    temp_path: &Path,
    pb: &ProgressBar,
) -> Result<String, FsError> {
    let mut file = tokio::fs::File::create(temp_path).await?;
    let mut hasher = Sha256::new();

    while let Some(bytes) = body
        .try_next()
        .await
        .map_err(|e| FsError::DownloadFailed(format!("读取下载流失败: {e}")))?
    {
        file.write_all(&bytes).await?;
        hasher.update(&bytes);
        pb.inc(bytes.len() as u64);
    }

    file.flush().await?;
    Ok(hex::encode(hasher.finalize()))
}

async fn validate_download_hash(
    remote_hash: &str,
    local_hash: &str,
    temp_path: &Path,
) -> Result<(), FsError> {
    if !remote_hash.is_empty() && local_hash != remote_hash {
        let _ = tokio::fs::remove_file(temp_path).await;
        return Err(FsError::HashMismatch);
    }

    if !remote_hash.is_empty() {
        info!("哈希校验通过，文件完整");
    }
    Ok(())
}

async fn ensure_parent_dir(path: &Path) -> Result<(), FsError> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ensure_parent_dir;

    #[tokio::test]
    async fn ensure_parent_dir_creates_nested_parent() {
        let root =
            std::env::temp_dir().join(format!("my-mini-fs-download-parent-{}", std::process::id()));
        let target = root.join("nested").join("hello.txt");

        let _ = tokio::fs::remove_dir_all(&root).await;
        ensure_parent_dir(&target).await.unwrap();

        assert!(root.join("nested").is_dir());

        tokio::fs::remove_dir_all(&root).await.unwrap();
    }
}
