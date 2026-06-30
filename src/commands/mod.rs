mod bucket;
mod copy;
mod delete;
mod download;
mod list;
mod move_object;
mod save_key;
mod stat;
mod sync;
mod upload;
mod upload_dir;

use crate::cli::Commands;
use crate::config::FsConfig;
use crate::error::FsError;
use aws_sdk_s3::Client as S3Client;

pub async fn execute_command(
    client: &S3Client,
    config: &FsConfig,
    command: &Commands,
) -> Result<(), FsError> {
    match command {
        Commands::Bucket { command } => {
            bucket::execute_bucket_command(client, config, command).await
        }
        Commands::Upload {
            local_path,
            object_name,
        } => {
            let object_name = upload::resolve_object_name(local_path, object_name.as_deref())?;
            upload::upload_file(client, config, local_path, &object_name).await
        }
        Commands::Download {
            object_name,
            local_path,
        } => download::download_file(client, config, object_name, local_path).await,
        Commands::List { prefix } => list::list_files(client, config, prefix.as_deref()).await,
        Commands::Delete { object_name } => delete::delete_file(client, config, object_name).await,
        Commands::Stat { object_name } => stat::stat_object(client, config, object_name).await,
        Commands::Copy {
            source_key,
            dest_key,
        } => copy::copy_object(client, config, source_key, dest_key).await,
        Commands::Move {
            source_key,
            dest_key,
        } => move_object::move_object(client, config, source_key, dest_key).await,
        Commands::Sync { local_dir, prefix } => {
            sync::sync_dir(client, config, local_dir, prefix).await
        }
        Commands::UploadDir { local_dir, prefix } => {
            upload_dir::upload_dir(client, config, local_dir, prefix).await
        }
        Commands::SaveKey {
            access_key,
            secret_key,
        } => save_key::save_key_to_keyring(access_key, secret_key).await,
        Commands::Gui { .. } => Err(FsError::Other("GUI 应由主入口启动".to_string())),
    }
}
