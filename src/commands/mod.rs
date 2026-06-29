mod delete;
mod download;
mod list;
mod save_key;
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
        Commands::Upload {
            local_path,
            object_name,
        } => upload::upload_file(client, config, local_path, object_name).await,
        Commands::Download {
            object_name,
            local_path,
        } => download::download_file(client, config, object_name, local_path).await,
        Commands::List => list::list_files(client, config).await,
        Commands::Delete { object_name } => delete::delete_file(client, config, object_name).await,
        Commands::UploadDir { local_dir, prefix } => {
            upload_dir::upload_dir(client, config, local_dir, prefix).await
        }
        Commands::SaveKey {
            access_key,
            secret_key,
        } => save_key::save_key_to_keyring(access_key, secret_key).await,
    }
}
