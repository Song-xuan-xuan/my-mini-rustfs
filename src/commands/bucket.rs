use crate::cli::BucketCommands;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn execute_bucket_command(
    client: &S3Client,
    command: &BucketCommands,
) -> Result<(), FsError> {
    match command {
        BucketCommands::Create { bucket } => create_bucket(client, bucket).await,
        BucketCommands::List => list_buckets(client).await,
        BucketCommands::Delete { bucket } => delete_bucket(client, bucket).await,
    }
}

async fn create_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    client
        .create_bucket()
        .bucket(bucket)
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("创建 bucket 失败: {e}")))?;

    info!("bucket 创建成功: {}", bucket);
    println!("bucket 创建成功: {}", bucket);
    Ok(())
}

async fn list_buckets(client: &S3Client) -> Result<(), FsError> {
    let response = client
        .list_buckets()
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("列出 bucket 失败: {e}")))?;

    println!("\n=== Bucket 列表 ===");
    for bucket in response.buckets() {
        println!("{}", bucket.name().unwrap_or(""));
    }

    Ok(())
}

async fn delete_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    client
        .delete_bucket()
        .bucket(bucket)
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("删除 bucket 失败: {e}")))?;

    info!("bucket 删除成功: {}", bucket);
    println!("bucket 删除成功: {}", bucket);
    Ok(())
}
