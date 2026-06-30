use crate::config::FsConfig;
use crate::error::FsError;
use crate::services::objects;
use aws_sdk_s3::Client as S3Client;

pub(super) async fn list_files(
    client: &S3Client,
    config: &FsConfig,
    prefix: Option<&str>,
) -> Result<(), FsError> {
    let objects = objects::list_objects(client, config, prefix).await?;

    println!("\n=== {} 文件列表 ===", config.bucket);
    println!("{:<40} {:<12} {}", "文件名", "大小(字节)", "ETag");
    println!("{}", "-".repeat(90));

    for obj in objects {
        println!("{:<40} {:<12} {}", obj.key, obj.size, obj.e_tag);
    }

    Ok(())
}
