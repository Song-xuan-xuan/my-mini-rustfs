use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::objects;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn delete_file(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<(), FsError> {
    objects::delete_object(client, config, object_name).await?;
    info!("删除成功: {}", object_name);
    println!("删除成功: {}", object_name);
    Ok(())
}
