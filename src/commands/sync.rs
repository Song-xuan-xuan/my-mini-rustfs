use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn sync_dir(
    client: &S3Client,
    config: &FsConfig,
    local_dir: &str,
    prefix: &str,
) -> Result<(), FsError> {
    let summary = transfers::sync_dir(client, config, local_dir, prefix).await?;

    println!(
        "同步完成：上传 {} 个，跳过 {} 个，失败 {} 个",
        summary.uploaded_count, summary.skipped_count, summary.failed_count
    );
    summary.ensure_all_synced()
}

#[cfg(test)]
mod tests {
    use crate::services::transfers::should_upload;

    #[test]
    fn uploads_when_remote_hash_is_missing() {
        assert!(should_upload("local-hash", None));
    }

    #[test]
    fn uploads_when_remote_hash_differs() {
        assert!(should_upload("local-hash", Some("remote-hash")));
    }

    #[test]
    fn skips_when_remote_hash_matches() {
        assert!(!should_upload("same-hash", Some("same-hash")));
    }
}
