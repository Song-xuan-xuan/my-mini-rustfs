use super::multipart_upload::{build_upload_body, should_use_multipart, upload_multipart_file};
use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers::{TransferResult, UploadDirSummary};
use crate::utils::{
    build_object_key, calculate_file_hash, collect_files_recursively, create_progress_bar,
    retry_operation,
};
use aws_sdk_s3::Client as S3Client;
use futures_util::{StreamExt, stream};
use indicatif::ProgressBar;
use std::path::{Path, PathBuf};
use tracing::{error, info};

const UPLOAD_DIR_CONCURRENCY: usize = 4;

pub(super) async fn upload_file(
    client: &S3Client,
    config: &FsConfig,
    local_path: &str,
    object_name: &str,
) -> Result<TransferResult, FsError> {
    let path = Path::new(local_path);
    if !path.exists() {
        return Err(FsError::FileNotFound(local_path.to_string()));
    }

    let local_hash = calculate_file_hash(path).await?;
    let file_size = tokio::fs::metadata(path).await?.len();
    let pb = create_progress_bar(file_size);
    pb.set_message(format!("正在上传 {}", local_path));

    upload_path(
        client,
        config,
        path,
        object_name,
        &local_hash,
        file_size,
        pb.clone(),
    )
    .await?;

    pb.finish_with_message(format!("{} 上传完成", local_path));
    info!(
        "上传成功: {} -> {}, sha256={}",
        local_path, object_name, local_hash
    );
    Ok(TransferResult {
        message: format!("上传完成：{} -> {}", local_path, object_name),
    })
}

async fn upload_path(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    local_hash: &str,
    file_size: u64,
    pb: ProgressBar,
) -> Result<(), FsError> {
    if should_use_multipart(file_size) {
        upload_multipart_file(client, config, path, object_name, local_hash, file_size, pb).await
    } else {
        upload_single_part_file(client, config, path, object_name, local_hash, file_size, pb).await
    }
}

async fn upload_single_part_file(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    local_hash: &str,
    file_size: u64,
    pb: ProgressBar,
) -> Result<(), FsError> {
    retry_operation("上传文件", || async {
        pb.set_position(0);
        let body = build_upload_body(path, pb.clone(), file_size).await?;

        client
            .put_object()
            .bucket(&config.bucket)
            .key(object_name)
            .metadata("hash", local_hash)
            .content_length(file_size as i64)
            .body(body)
            .send()
            .await
            .map_err(|e| FsError::UploadFailed(format!("{e:?}")))?;

        Ok(())
    })
    .await
}

pub(super) async fn upload_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<UploadDirSummary, FsError> {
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

    Ok(summarize_upload_results(results))
}

async fn upload_one_file(
    client: &S3Client,
    config: &FsConfig,
    base_dir: &Path,
    path: PathBuf,
    prefix: &str,
) -> (String, Result<(), FsError>) {
    let local_path = path.display().to_string();
    let result = async {
        let object_name = build_object_key(base_dir, &path, prefix)?;
        let local_path = path_to_str(&path)?;
        upload_file(client, config, local_path, &object_name)
            .await
            .map(|_| ())
    }
    .await;

    (local_path, result)
}

fn summarize_upload_results(results: Vec<(String, Result<(), FsError>)>) -> UploadDirSummary {
    let mut summary = UploadDirSummary::default();
    for (local_path, result) in results {
        summary.record_result(result.is_ok());
        if let Err(err) = result {
            error!("上传 {} 失败: {:?}", local_path, err);
        }
    }
    summary
}

fn path_to_str(path: &Path) -> Result<&str, FsError> {
    path.to_str()
        .ok_or_else(|| FsError::InvalidPath(format!("本地路径不是有效 UTF-8: {}", path.display())))
}
