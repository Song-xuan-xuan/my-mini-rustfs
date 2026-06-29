use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn copy_object(
    client: &S3Client,
    config: &FsConfig,
    source_key: &str,
    dest_key: &str,
) -> Result<(), FsError> {
    let copy_source = format!("{}/{}", config.bucket, source_key);

    client
        .copy_object()
        .bucket(&config.bucket)
        .copy_source(copy_source)
        .key(dest_key)
        .send()
        .await
        .map_err(|e| FsError::CopyFailed(e.to_string()))?;

    info!("复制成功: {} -> {}", source_key, dest_key);
    println!("复制成功: {} -> {}", source_key, dest_key);
    Ok(())
}
