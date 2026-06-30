use clap::Parser;
use my_mini_fs::cli::{Cli, Commands};
use my_mini_fs::client::build_s3_client;
use my_mini_fs::commands;
use my_mini_fs::config::FsConfig;
use my_mini_fs::error::FsError;
use my_mini_fs::web;

#[tokio::main]
async fn main() -> Result<(), FsError> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let mut config = FsConfig::load()?;
    cli.apply_overrides(&mut config);

    if let Commands::Gui { host, port } = &cli.command {
        return web::serve(config, host, *port).await;
    }

    let client = build_s3_client(&config).await;
    commands::execute_command(&client, &config, &cli.command).await
}
