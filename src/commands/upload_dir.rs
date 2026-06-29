use super::upload;
use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;
use std::path::Path;
use tracing::{error, info};

pub(super) async fn upload_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<(), FsError> {
    let dir = Path::new(local_dir);
    if !dir.is_dir() {
        return Err(FsError::FileNotFound(local_dir.to_string()));
    }

    let mut entries = tokio::fs::read_dir(dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.is_file() {
            let file_name = path.file_name().unwrap().to_str().unwrap().to_string();
            let object_name = if prefix.is_empty() {
                file_name.clone()
            } else {
                format!("{}/{}", prefix.trim_end_matches('/'), file_name)
            };
            let local_path = path.to_str().unwrap().to_string();
            if let Err(e) = upload::upload_file(client, config, &local_path, &object_name).await {
                error!("上传 {} 失败: {:?}", local_path, e);
            }
        }
    }

    info!("文件夹 {} 批量上传完成", local_dir);
    Ok(())
}
