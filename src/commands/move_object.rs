use super::{copy, delete};
use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn move_object(
    client: &S3Client,
    config: &FsConfig,
    source_key: &str,
    dest_key: &str,
) -> Result<(), FsError> {
    copy::copy_object(client, config, source_key, dest_key).await?;
    delete::delete_file(client, config, source_key).await?;

    info!("移动成功: {} -> {}", source_key, dest_key);
    println!("移动成功: {} -> {}", source_key, dest_key);
    Ok(())
}
