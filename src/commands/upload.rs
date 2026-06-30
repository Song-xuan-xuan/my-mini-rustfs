use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::transfers;
use aws_sdk_s3::Client as S3Client;

pub(super) fn resolve_object_name(
    local_path: &str,
    object_name: Option<&str>,
) -> Result<String, FsError> {
    transfers::resolve_object_name(local_path, object_name)
}

pub(super) async fn upload_file(
    client: &S3Client,
    config: &FsConfig,
    local_path: &str,
    object_name: &str,
) -> Result<(), FsError> {
    transfers::upload_file(client, config, local_path, object_name).await?;
    Ok(())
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
