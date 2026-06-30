use crate::error::FsError;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use toml::Value;

pub const KEYRING_SERVICE: &str = "my-mini-fs";
pub const KEYRING_ACCOUNT: &str = "rustfs-credentials";

#[derive(Debug, Deserialize, Clone)]
pub struct FsConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCredentials {
    pub access_key: String,
    pub secret_key: String,
}

impl StoredCredentials {
    pub fn new(access_key: &str, secret_key: &str) -> Self {
        Self {
            access_key: access_key.to_string(),
            secret_key: secret_key.to_string(),
        }
    }

    pub fn parse(value: &str) -> Result<Self, FsError> {
        let Some((access_key, secret_key)) = value.split_once(':') else {
            return Err(FsError::Other("密钥环凭据格式无效".to_string()));
        };

        if access_key.is_empty() || secret_key.is_empty() {
            return Err(FsError::Other("密钥环凭据格式无效".to_string()));
        }

        Ok(Self::new(access_key, secret_key))
    }

    pub fn to_keyring_value(&self) -> String {
        format!("{}:{}", self.access_key, self.secret_key)
    }

    pub fn from_keyring_password_result(
        result: Result<String, keyring::Error>,
    ) -> Result<Option<Self>, FsError> {
        match result {
            Ok(value) => Ok(Some(Self::parse(&value)?)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(keyring::Error::PlatformFailure(_)) => Ok(None),
            Err(err) => Err(FsError::KeyringError(err)),
        }
    }
}

impl FsConfig {
    pub fn config_path() -> PathBuf {
        dirs::home_dir()
            .map(|dir| dir.join(".mini-fs").join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("config.toml"))
    }

    pub fn defaults() -> Self {
        Self {
            endpoint: "http://127.0.0.1:9000".to_string(),
            access_key: "mycustomaccesskey".to_string(),
            secret_key: "mycustomsecretkey123".to_string(),
            bucket: "my-bucket".to_string(),
        }
    }

    pub fn with_stored_credentials(mut self, credentials: Option<StoredCredentials>) -> Self {
        if let Some(credentials) = credentials {
            self.access_key = credentials.access_key;
            self.secret_key = credentials.secret_key;
        }

        self
    }

    // 加载配置：优先读取 ~/.mini-fs/config.toml，支持环境变量覆盖
    pub fn load() -> Result<Self, FsError> {
        let config_path = Self::config_path();

        let defaults = Self::defaults().with_stored_credentials(load_stored_credentials()?);
        let mut builder = config::Config::builder()
            .set_default("endpoint", defaults.endpoint)?
            .set_default("access_key", defaults.access_key)?
            .set_default("secret_key", defaults.secret_key)?
            .set_default("bucket", defaults.bucket)?;

        if config_path.exists() {
            builder = builder
                .add_source(config::File::from(config_path).format(config::FileFormat::Toml));
        }

        let settings = builder
            .add_source(config::Environment::with_prefix("MINI_FS"))
            .build()?;

        Ok(settings.try_deserialize()?)
    }

    pub fn save_bucket(bucket: &str) -> Result<(), FsError> {
        Self::save_bucket_to_path(&Self::config_path(), bucket)
    }

    pub fn save_bucket_to_path(path: &Path, bucket: &str) -> Result<(), FsError> {
        let bucket = Self::normalize_bucket_name(bucket)?;
        let mut table = read_config_table(path)?;
        table.insert("bucket".to_string(), Value::String(bucket));
        write_config_table(path, table)
    }

    pub fn normalize_bucket_name(bucket: &str) -> Result<String, FsError> {
        let bucket = bucket.trim();
        if bucket.is_empty() {
            return Err(FsError::Other("bucket 名称不能为空".to_string()));
        }

        Ok(bucket.to_string())
    }
}

fn load_stored_credentials() -> Result<Option<StoredCredentials>, FsError> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
    StoredCredentials::from_keyring_password_result(entry.get_password())
}

fn read_config_table(path: &Path) -> Result<toml::map::Map<String, Value>, FsError> {
    if !path.exists() {
        return Ok(toml::map::Map::new());
    }

    let content =
        std::fs::read_to_string(path).map_err(|err| config_io_error(path, "读取", err))?;
    if content.trim().is_empty() {
        return Ok(toml::map::Map::new());
    }

    match content.parse::<Value>().map_err(|err| {
        FsError::ConfigError(format!("配置文件解析失败 {}: {err}", path.display()))
    })? {
        Value::Table(table) => Ok(table),
        _ => Err(FsError::ConfigError("配置文件必须是 TOML 表".to_string())),
    }
}

fn write_config_table(path: &Path, table: toml::map::Map<String, Value>) -> Result<(), FsError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| config_io_error(parent, "创建", err))?;
    }

    let content = toml::to_string_pretty(&Value::Table(table))
        .map_err(|err| FsError::ConfigError(format!("配置序列化失败: {err}")))?;
    std::fs::write(path, content).map_err(|err| config_io_error(path, "写入", err))
}

fn config_io_error(path: &Path, action: &str, err: std::io::Error) -> FsError {
    FsError::ConfigError(format!("配置文件{action}失败 {}: {err}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::{FsConfig, StoredCredentials};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_config_path(name: &str) -> PathBuf {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be valid")
            .as_nanos();

        std::env::temp_dir()
            .join(format!("my-mini-fs-{name}-{}-{now}", std::process::id()))
            .join("config.toml")
    }

    #[test]
    fn parses_saved_credentials() {
        let credentials = StoredCredentials::parse("access-key:secret-key")
            .expect("saved credentials should parse");

        assert_eq!("access-key", credentials.access_key);
        assert_eq!("secret-key", credentials.secret_key);
    }

    #[test]
    fn rejects_malformed_saved_credentials() {
        let err = StoredCredentials::parse("missing-separator")
            .expect_err("malformed credentials should fail");

        assert_eq!("密钥环凭据格式无效", err.to_string());
    }

    #[test]
    fn applies_keyring_credentials_to_default_config() {
        let config = FsConfig::defaults().with_stored_credentials(Some(StoredCredentials {
            access_key: "saved-access".to_string(),
            secret_key: "saved-secret".to_string(),
        }));

        assert_eq!("saved-access", config.access_key);
        assert_eq!("saved-secret", config.secret_key);
    }

    #[test]
    fn leaves_defaults_when_keyring_credentials_are_missing() {
        let config = FsConfig::defaults().with_stored_credentials(None);

        assert_eq!("mycustomaccesskey", config.access_key);
        assert_eq!("mycustomsecretkey123", config.secret_key);
    }

    #[test]
    fn ignores_missing_keyring_entry() {
        let credentials =
            StoredCredentials::from_keyring_password_result(Err(keyring::Error::NoEntry))
                .expect("missing keyring entry should not fail");

        assert_eq!(None, credentials);
    }

    #[test]
    fn save_bucket_to_path_creates_config_file_with_selected_bucket() {
        let path = temp_config_path("create");

        FsConfig::save_bucket_to_path(&path, "photos").expect("bucket should be saved");

        let content = std::fs::read_to_string(&path).expect("config file should exist");
        assert!(content.contains("bucket = \"photos\""));

        let _ = std::fs::remove_dir_all(path.parent().expect("config path should have parent"));
    }

    #[test]
    fn save_bucket_to_path_preserves_existing_config_fields() {
        let path = temp_config_path("preserve");
        std::fs::create_dir_all(path.parent().expect("config path should have parent"))
            .expect("config directory should be created");
        std::fs::write(
            &path,
            r#"endpoint = "http://127.0.0.1:9000"
access_key = "saved-access"
secret_key = "saved-secret"
bucket = "old-bucket"
"#,
        )
        .expect("config file should be written");

        FsConfig::save_bucket_to_path(&path, "photos").expect("bucket should be saved");

        let content = std::fs::read_to_string(&path).expect("config file should exist");
        assert!(content.contains("endpoint = \"http://127.0.0.1:9000\""));
        assert!(content.contains("access_key = \"saved-access\""));
        assert!(content.contains("secret_key = \"saved-secret\""));
        assert!(content.contains("bucket = \"photos\""));

        let _ = std::fs::remove_dir_all(path.parent().expect("config path should have parent"));
    }

    #[test]
    fn save_bucket_to_path_rejects_empty_bucket_name() {
        let path = temp_config_path("empty");

        let err =
            FsConfig::save_bucket_to_path(&path, "  ").expect_err("empty bucket name should fail");

        assert_eq!("bucket 名称不能为空", err.to_string());
    }
}
