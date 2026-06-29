use crate::error::FsError;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct FsConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
}

impl FsConfig {
    // 加载配置：优先读取 ~/.mini-fs/config.toml，支持环境变量覆盖
    pub fn load() -> Result<Self, FsError> {
        let config_dir = dirs::home_dir()
            .map(|dir| dir.join(".mini-fs").join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("config.toml"));

        let mut builder = config::Config::builder()
            .set_default("endpoint", "http://127.0.0.1:9000")?
            .set_default("access_key", "mycustomaccesskey")?
            .set_default("secret_key", "mycustomsecretkey123")?
            .set_default("bucket", "my-bucket")?;

        if config_dir.exists() {
            builder =
                builder.add_source(config::File::from(config_dir).format(config::FileFormat::Toml));
        }

        let settings = builder
            .add_source(config::Environment::with_prefix("MINI_FS"))
            .build()?;

        Ok(settings.try_deserialize()?)
    }
}
