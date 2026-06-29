use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{calculate_file_hash, create_progress_bar};
use aws_sdk_s3::Client as S3Client;
use std::path::Path;
use tracing::info;

pub(super) async fn download_file(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    local_path: &str,
) -> Result<(), FsError> {
    let response = client
        .get_object()
        .bucket(&config.bucket)
        .key(object_name)
        .send()
        .await
        .map_err(|e| FsError::Other(format!("下载失败: {e}")))?;

    let file_size = response.content_length().unwrap_or(0).max(0) as u64;
    let remote_hash = response
        .metadata()
        .and_then(|m| m.get("hash"))
        .cloned()
        .unwrap_or_default();

    let pb = create_progress_bar(file_size);
    pb.set_message(format!("正在下载 {}", object_name));

    let bytes = response
        .body
        .collect()
        .await
        .map_err(|e| FsError::Other(format!("读取下载流失败: {e}")))?
        .into_bytes();

    tokio::fs::write(local_path, &bytes).await?;
    pb.inc(bytes.len() as u64);
    pb.finish_with_message(format!("{} 下载完成", object_name));

    if !remote_hash.is_empty() {
        let local_hash = calculate_file_hash(Path::new(local_path)).await?;
        if local_hash != remote_hash {
            tokio::fs::remove_file(local_path).await?;
            return Err(FsError::HashMismatch);
        }
        info!("哈希校验通过，文件完整");
    }

    Ok(())
}
