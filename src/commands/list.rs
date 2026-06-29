use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn list_files(client: &S3Client, config: &FsConfig) -> Result<(), FsError> {
    let response = client
        .list_objects_v2()
        .bucket(&config.bucket)
        .send()
        .await
        .map_err(|e| FsError::Other(format!("列出文件失败: {e:?}")))?;

    println!("\n=== {} 文件列表 ===", config.bucket);
    println!("{:<40} {:<12} {}", "文件名", "大小(字节)", "ETag");
    println!("{}", "-".repeat(90));

    for obj in response.contents() {
        let key = obj.key().unwrap_or("");
        let size = obj.size().unwrap_or(0);
        let etag = obj.e_tag().unwrap_or("");
        println!("{:<40} {:<12} {}", key, size, etag);
    }

    Ok(())
}
