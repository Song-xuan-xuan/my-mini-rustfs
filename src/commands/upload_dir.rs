use super::upload;
use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{build_object_key, collect_files_recursively};
use aws_sdk_s3::Client as S3Client;
use futures_util::{StreamExt, stream};
use std::path::Path;
use tracing::{error, info};

const UPLOAD_DIR_CONCURRENCY: usize = 4;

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

    let files = collect_files_recursively(dir).await?;
    let results = stream::iter(files)
        .map(|path| upload_one_file(client, config, dir, path, prefix))
        .buffer_unordered(UPLOAD_DIR_CONCURRENCY)
        .collect::<Vec<_>>()
        .await;

    let mut summary = UploadSummary::default();
    for (local_path, result) in results {
        summary.record_result(result.is_ok());
        if let Err(err) = result {
            error!("上传 {} 失败: {:?}", local_path, err);
        }
    }

    println!(
        "目录上传完成：成功 {} 个，失败 {} 个",
        summary.success_count, summary.fail_count
    );
    info!("文件夹 {} 批量上传完成", local_dir);
    summary.ensure_all_uploaded()
}

async fn upload_one_file(
    client: &S3Client,
    config: &FsConfig,
    base_dir: &Path,
    path: std::path::PathBuf,
    prefix: &str,
) -> (String, Result<(), FsError>) {
    let local_path = path.display().to_string();
    let result = async {
        let object_name = build_object_key(base_dir, &path, prefix)?;
        let local_path = path.to_str().ok_or_else(|| {
            FsError::InvalidPath(format!("本地路径不是有效 UTF-8: {}", path.display()))
        })?;

        upload::upload_file(client, config, local_path, &object_name).await
    }
    .await;

    (local_path, result)
}

#[derive(Default)]
struct UploadSummary {
    success_count: usize,
    fail_count: usize,
}

impl UploadSummary {
    fn record_success(&mut self) {
        self.success_count += 1;
    }

    fn record_failure(&mut self) {
        self.fail_count += 1;
    }

    fn record_result(&mut self, is_success: bool) {
        if is_success {
            self.record_success();
        } else {
            self.record_failure();
        }
    }

    fn ensure_all_uploaded(&self) -> Result<(), FsError> {
        if self.fail_count == 0 {
            return Ok(());
        }

        Err(FsError::Other(format!(
            "目录上传部分失败：成功 {} 个，失败 {} 个",
            self.success_count, self.fail_count
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::UploadSummary;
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

    #[test]
    fn upload_summary_reports_partial_failure() {
        let mut summary = UploadSummary::default();
        summary.record_success();
        summary.record_failure();

        let err = summary
            .ensure_all_uploaded()
            .expect_err("partial failure should be reported");

        assert_eq!("目录上传部分失败：成功 1 个，失败 1 个", err.to_string());
    }

    #[test]
    fn upload_summary_records_upload_results() {
        let mut summary = UploadSummary::default();

        summary.record_result(true);
        summary.record_result(false);
        summary.record_result(true);

        assert_eq!(2, summary.success_count);
        assert_eq!(1, summary.fail_count);
    }
}
