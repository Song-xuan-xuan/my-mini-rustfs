use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn download_file(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    local_path: &str,
) -> Result<(), FsError> {
    transfers::download_to_path(client, config, object_name, local_path).await?;
    Ok(())
}
