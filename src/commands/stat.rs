use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::objects;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn stat_object(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<(), FsError> {
    let detail = objects::stat_object(client, config, object_name).await?;

    println!("Object: {}", detail.key);
    println!("Bucket: {}", detail.bucket);
    println!("Size: {} bytes", detail.size);
    println!("ETag: {}", detail.e_tag);
    println!("Last Modified: {}", detail.last_modified);
    println!("SHA256: {}", detail.sha256);

    Ok(())
}
