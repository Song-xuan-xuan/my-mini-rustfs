mod cli;
mod client;
mod commands;
mod config;
mod error;
mod utils;

use clap::Parser;
use cli::Cli;
use client::build_s3_client;
use config::FsConfig;
use error::FsError;

#[tokio::main]
async fn main() -> Result<(), FsError> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    let mut config = FsConfig::load()?;
    cli.apply_overrides(&mut config);

    let client = build_s3_client(&config).await;
    commands::execute_command(&client, &config, &cli.command).await
}
