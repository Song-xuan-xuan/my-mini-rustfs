use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers;
use aws_sdk_s3::Client as S3Client;
use tracing::info;

pub(super) async fn upload_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<(), FsError> {
    let summary = transfers::upload_dir(client, config, local_dir, prefix).await?;

    println!(
        "目录上传完成：成功 {} 个，失败 {} 个",
        summary.success_count, summary.fail_count
    );
    info!("文件夹 {} 批量上传完成", local_dir);
    summary.ensure_all_uploaded()
}

#[cfg(test)]
mod tests {
    use crate::utils::collect_files_recursively;
    use std::path::PathBuf;

    #[tokio::test]
    async fn collects_files_recursively() {
        let root =
            std::env::temp_dir().join(format!("my-mini-fs-collect-files-{}", std::process::id()));
        let nested = root.join("img");
        let file_a = root.join("a.txt");
        let file_b = nested.join("b.txt");

        let _ = tokio::fs::remove_dir_all(&root).await;
        tokio::fs::create_dir_all(&nested).await.unwrap();
        tokio::fs::write(&file_a, "hello").await.unwrap();
        tokio::fs::write(&file_b, "image").await.unwrap();

        let mut files = collect_files_recursively(&root).await.unwrap();
        files.sort();

        assert_eq!(vec![PathBuf::from(&file_a), PathBuf::from(&file_b)], files);

        tokio::fs::remove_dir_all(&root).await.unwrap();
    }
}
