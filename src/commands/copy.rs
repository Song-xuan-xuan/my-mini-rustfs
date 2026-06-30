use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::objects;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn copy_object(
    client: &S3Client,
    config: &FsConfig,
    source_key: &str,
    dest_key: &str,
) -> Result<(), FsError> {
    objects::copy_object(client, config, source_key, dest_key).await?;
    info!("复制成功: {} -> {}", source_key, dest_key);
    println!("复制成功: {} -> {}", source_key, dest_key);
    Ok(())
}
