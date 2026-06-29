use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn stat_object(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
) -> Result<(), FsError> {
    let response = client
        .head_object()
        .bucket(&config.bucket)
        .key(object_name)
        .send()
        .await
        .map_err(|e| FsError::StatFailed(e.to_string()))?;

    println!("Object: {}", object_name);
    println!("Bucket: {}", config.bucket);
    println!("Size: {} bytes", response.content_length().unwrap_or(0));
    println!("ETag: {}", response.e_tag().unwrap_or(""));
    println!(
        "Last Modified: {}",
        response
            .last_modified()
            .map(|time| time.to_string())
            .unwrap_or_else(|| "-".to_string())
    );
    println!(
        "SHA256: {}",
        response
            .metadata()
            .and_then(|metadata| metadata.get("hash"))
            .map(String::as_str)
            .unwrap_or("")
    );

    Ok(())
}
