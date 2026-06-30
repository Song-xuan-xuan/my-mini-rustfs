use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BucketInfo {
    pub name: String,
}

impl BucketInfo {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

pub async fn create_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    client
        .create_bucket()
        .bucket(bucket)
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("创建 bucket 失败: {e}")))?;

    Ok(())
}

pub async fn list_buckets(client: &S3Client) -> Result<Vec<BucketInfo>, FsError> {
    let response = client
        .list_buckets()
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("列出 bucket 失败: {e}")))?;

    Ok(response
        .buckets()
        .iter()
        .map(|bucket| BucketInfo::new(bucket.name().unwrap_or_default()))
        .collect())
}

pub async fn delete_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError> {
    client
        .delete_bucket()
        .bucket(bucket)
        .send()
        .await
        .map_err(|e| FsError::BucketFailed(format!("删除 bucket 失败: {e}")))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::BucketInfo;

    #[test]
    fn bucket_info_keeps_bucket_name() {
        let bucket = BucketInfo::new("demo-bucket");

        assert_eq!("demo-bucket", bucket.name);
    }
}
