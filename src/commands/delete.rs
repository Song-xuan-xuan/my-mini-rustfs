use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn delete_file(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<(), FsError> {
    client
        .delete_object()
        .bucket(&config.bucket)
        .key(object_name)
        .send()
        .await
        .map_err(|e| FsError::DeleteFailed(e.to_string()))?;

    info!("删除成功: {}", object_name);
    println!("删除成功: {}", object_name);
    Ok(())
}
