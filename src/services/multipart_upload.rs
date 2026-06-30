use crate::config::FsConfig;
use crate::error::FsError;
use crate::utils::{ProgressReader, retry_operation};
use aws_sdk_s3::Client as S3Client;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart};
use futures_util::TryStreamExt;
use http_body::Frame;
use http_body_util::StreamBody;
use std::path::Path;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;
use tracing::warn;

const UPLOAD_BUFFER_SIZE: usize = 32 * 1024;
const MULTIPART_THRESHOLD: u64 = 64 * 1024 * 1024;
const MULTIPART_PART_SIZE: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
struct UploadPartPlan {
    part_number: i32,
    offset: u64,
    length: u64,
}

pub(super) fn should_use_multipart(file_size: u64) -> bool {
    file_size >= MULTIPART_THRESHOLD
}

pub(super) async fn build_upload_body(
    path: &Path,
    pb: indicatif::ProgressBar,
    file_size: u64,
) -> Result<ByteStream, FsError> {
    let file = tokio::fs::File::open(path).await?;
    let reader = ProgressReader::new(file.take(file_size), pb);
    let stream = ReaderStream::with_capacity(reader, UPLOAD_BUFFER_SIZE).map_ok(Frame::data);
    let body = StreamBody::new(stream);

    Ok(ByteStream::from_body_1_x(body))
}

pub(super) async fn upload_multipart_file(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    local_hash: &str,
    file_size: u64,
    pb: indicatif::ProgressBar,
) -> Result<(), FsError> {
    let upload_id = start_multipart_upload(client, config, object_name, local_hash).await?;
    let upload_result =
        upload_multipart_parts(client, config, path, object_name, &upload_id, file_size, pb).await;

    match upload_result {
        Ok(parts) => {
            complete_multipart_upload(client, config, object_name, &upload_id, parts).await
        }
        Err(err) => {
            abort_multipart_upload(client, config, object_name, &upload_id).await;
            Err(err)
        }
    }
}

async fn build_upload_part_body(
    path: &Path,
    pb: indicatif::ProgressBar,
    part: &UploadPartPlan,
) -> Result<ByteStream, FsError> {
    let mut file = tokio::fs::File::open(path).await?;
    file.seek(std::io::SeekFrom::Start(part.offset)).await?;
    let reader = ProgressReader::new(file.take(part.length), pb);
    let stream = ReaderStream::with_capacity(reader, UPLOAD_BUFFER_SIZE).map_ok(Frame::data);
    let body = StreamBody::new(stream);

    Ok(ByteStream::from_body_1_x(body))
}

fn build_multipart_plan(file_size: u64, part_size: u64) -> Vec<UploadPartPlan> {
    let mut offset = 0;
    let mut part_number = 1;
    let mut plan = Vec::new();

    while offset < file_size {
        let remaining = file_size - offset;
        let length = remaining.min(part_size);
        plan.push(UploadPartPlan {
            part_number,
            offset,
            length,
        });
        offset += length;
        part_number += 1;
    }

    plan
}

async fn start_multipart_upload(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    local_hash: &str,
) -> Result<String, FsError> {
    let response = retry_operation("创建分片上传", || async {
        client
            .create_multipart_upload()
            .bucket(&config.bucket)
            .key(object_name)
            .metadata("hash", local_hash)
            .send()
            .await
            .map_err(|e| FsError::UploadFailed(format!("创建分片上传失败: {e:?}")))
    })
    .await?;

    response
        .upload_id()
        .map(String::from)
        .ok_or_else(|| FsError::UploadFailed("创建分片上传失败: 响应缺少 upload_id".to_string()))
}

async fn upload_multipart_parts(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    upload_id: &str,
    file_size: u64,
    pb: indicatif::ProgressBar,
) -> Result<Vec<CompletedPart>, FsError> {
    let mut completed_parts = Vec::new();
    for part in build_multipart_plan(file_size, MULTIPART_PART_SIZE) {
        completed_parts.push(
            upload_multipart_part(
                client,
                config,
                path,
                object_name,
                upload_id,
                &part,
                pb.clone(),
            )
            .await?,
        );
    }

    Ok(completed_parts)
}

async fn upload_multipart_part(
    client: &S3Client,
    config: &FsConfig,
    path: &Path,
    object_name: &str,
    upload_id: &str,
    part: &UploadPartPlan,
    pb: indicatif::ProgressBar,
) -> Result<CompletedPart, FsError> {
    let response = retry_operation("上传分片", || async {
        pb.set_position(part.offset);
        let body = build_upload_part_body(path, pb.clone(), part).await?;
        client
            .upload_part()
            .bucket(&config.bucket)
            .key(object_name)
            .upload_id(upload_id)
            .part_number(part.part_number)
            .content_length(part.length as i64)
            .body(body)
            .send()
            .await
            .map_err(|e| FsError::UploadFailed(format!("上传分片失败: {e:?}")))
    })
    .await?;

    let e_tag = response
        .e_tag()
        .ok_or_else(|| FsError::UploadFailed("上传分片失败: 响应缺少 ETag".to_string()))?;
    Ok(CompletedPart::builder()
        .e_tag(e_tag)
        .part_number(part.part_number)
        .build())
}

async fn complete_multipart_upload(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    upload_id: &str,
    parts: Vec<CompletedPart>,
) -> Result<(), FsError> {
    let completed_upload = CompletedMultipartUpload::builder()
        .set_parts(Some(parts))
        .build();
    client
        .complete_multipart_upload()
        .bucket(&config.bucket)
        .key(object_name)
        .upload_id(upload_id)
        .multipart_upload(completed_upload)
        .send()
        .await
        .map_err(|e| FsError::UploadFailed(format!("完成分片上传失败: {e:?}")))?;

    Ok(())
}

async fn abort_multipart_upload(
    client: &S3Client,
    config: &FsConfig,
    object_name: &str,
    upload_id: &str,
) {
    if let Err(err) = client
        .abort_multipart_upload()
        .bucket(&config.bucket)
        .key(object_name)
        .upload_id(upload_id)
        .send()
        .await
    {
        warn!("终止分片上传失败: {:?}", err);
    }
}

#[cfg(test)]
mod tests {
    use super::{UploadPartPlan, build_multipart_plan, should_use_multipart};

    #[test]
    fn uses_multipart_at_threshold() {
        assert!(!should_use_multipart(64 * 1024 * 1024 - 1));
        assert!(should_use_multipart(64 * 1024 * 1024));
    }

    #[test]
    fn builds_multipart_plan_with_final_short_part() {
        let plan = build_multipart_plan(11, 5);

        assert_eq!(
            vec![
                UploadPartPlan {
                    part_number: 1,
                    offset: 0,
                    length: 5,
                },
                UploadPartPlan {
                    part_number: 2,
                    offset: 5,
                    length: 5,
                },
                UploadPartPlan {
                    part_number: 3,
                    offset: 10,
                    length: 1,
                },
            ],
            plan
        );
    }
}
