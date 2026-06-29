use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{calculate_file_hash, create_progress_bar};
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::primitives::ByteStream;
use std::path::Path;
use tracing::info;

pub(super) async fn upload_file(
    client: &S3Client,
    config: &FsConfig,
    local_path: &str,
    object_name: &str,
) -> Result<(), FsError> {
    let path = Path::new(local_path);
    if !path.exists() {
        return Err(FsError::FileNotFound(local_path.to_string()));
    }

    let local_hash = calculate_file_hash(path).await?;
    let file_size = tokio::fs::metadata(path).await?.len();
    let pb = create_progress_bar(file_size);
    pb.set_message(format!("正在上传 {}", local_path));

    let body = ByteStream::from_path(path)
        .await
        .map_err(|e| FsError::Other(format!("读取上传文件失败: {e}")))?;

    client
        .put_object()
        .bucket(&config.bucket)
        .key(object_name)
        .metadata("hash", local_hash.clone())
        .body(body)
        .send()
        .await
        .map_err(|e| FsError::Other(format!("上传失败: {e:?}")))?;

    pb.inc(file_size);
    pb.finish_with_message(format!("{} 上传完成", local_path));
    info!(
        "上传成功: {} -> {}, sha256={}",
        local_path, object_name, local_hash
    );
    Ok(())
}
