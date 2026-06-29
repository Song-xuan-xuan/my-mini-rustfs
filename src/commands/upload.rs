use super::multipart_upload::{build_upload_body, should_use_multipart, upload_multipart_file};
use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{calculate_file_hash, create_progress_bar, retry_operation};
use aws_sdk_s3::Client as S3Client;
use std::path::Path;
use tracing::info;

pub(super) fn resolve_object_name(
    local_path: &str,
    object_name: Option<&str>,
) -> Result<String, FsError> {
    if let Some(object_name) = object_name {
        return Ok(object_name.to_string());
    }

    Path::new(local_path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(String::from)
        .ok_or_else(|| FsError::InvalidObjectName(format!("无法从路径推断对象名: {local_path}")))
}

pub(super) async fn upload_file(
    client: &S3Client,
    config: &FsConfig,
    local_path: &str,
    object_name: &str,
) -> Result<(), FsError> {
    let path = Path::new(local_path);
    if !path.exists() {
        return Err(FsError::FileNotFound(local_path.to_string()));
    }

    let local_hash = calculate_file_hash(path).await?;
    let file_size = tokio::fs::metadata(path).await?.len();
    let pb = create_progress_bar(file_size);
    pb.set_message(format!("正在上传 {}", local_path));

    if should_use_multipart(file_size) {
        upload_multipart_file(
            client,
            config,
            path,
            object_name,
            &local_hash,
            file_size,
            pb.clone(),
        )
        .await?;
    } else {
        upload_single_part_file(
            client,
            config,
            path,
            object_name,
            &local_hash,
            file_size,
            pb.clone(),
        )
        .await?;
    }

    pb.finish_with_message(format!("{} 上传完成", local_path));
    info!(
        "上传成功: {} -> {}, sha256={}",
        local_path, object_name, local_hash
    );
    Ok(())
}

async fn upload_single_part_file(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    local_hash: &str,
    file_size: u64,
    pb: indicatif::ProgressBar,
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

#[cfg(test)]
mod tests {
    use super::resolve_object_name;

    #[test]
    fn resolves_explicit_object_name() {
        let object_name = resolve_object_name("/tmp/hello.txt", Some("docs/hello.txt"))
            .expect("explicit object name should resolve");

        assert_eq!("docs/hello.txt", object_name);
    }

    #[test]
    fn infers_object_name_from_local_file_name() {
        let object_name =
            resolve_object_name("/tmp/hello.txt", None).expect("file name should be inferred");

        assert_eq!("hello.txt", object_name);
    }
}
