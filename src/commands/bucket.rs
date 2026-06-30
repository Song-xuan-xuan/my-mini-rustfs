use crate::cli::BucketCommands;
use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::buckets;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn execute_bucket_command(
    client: &S3Client,
    config: &FsConfig,
    command: &BucketCommands,
) -> Result<(), FsError> {
    match command {
        BucketCommands::Create { bucket } => create_bucket(client, bucket).await,
        BucketCommands::List => list_buckets(client).await,
        BucketCommands::Delete { bucket } => delete_bucket(client, bucket).await,
        BucketCommands::Use { bucket } => use_bucket(bucket).await,
        BucketCommands::Current => current_bucket(config).await,
    }
}

async fn create_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    buckets::create_bucket(client, bucket).await?;
    info!("bucket 创建成功: {}", bucket);
    println!("bucket 创建成功: {}", bucket);
    Ok(())
}

async fn list_buckets(client: &S3Client) -> Result<(), FsError> {
    let buckets = buckets::list_buckets(client).await?;

    println!("\n=== Bucket 列表 ===");
    for bucket in buckets {
        println!("{}", bucket.name);
    }

    Ok(())
}

async fn delete_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    buckets::delete_bucket(client, bucket).await?;
    info!("bucket 删除成功: {}", bucket);
    println!("bucket 删除成功: {}", bucket);
    Ok(())
}

async fn use_bucket(bucket: &str) -> Result<(), FsError> {
    let bucket = FsConfig::normalize_bucket_name(bucket)?;
    FsConfig::save_bucket(&bucket)?;
    info!("当前 bucket 已切换为: {}", bucket);
    println!("当前 bucket 已切换为: {}", bucket);
    Ok(())
}

async fn current_bucket(config: &FsConfig) -> Result<(), FsError> {
    println!("{}", config.bucket);
    Ok(())
}
