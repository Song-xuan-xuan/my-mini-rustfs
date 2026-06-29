use crate::error::FsError;
use serde::Deserialize;
use std::path::PathBuf;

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
        let config_dir = dirs::home_dir()
            .map(|dir| dir.join(".mini-fs").join("config.toml"))
            .unwrap_or_else(|| PathBuf::from("config.toml"));

        let defaults = Self::defaults().with_stored_credentials(load_stored_credentials()?);
        let mut builder = config::Config::builder()
            .set_default("endpoint", defaults.endpoint)?
            .set_default("access_key", defaults.access_key)?
            .set_default("secret_key", defaults.secret_key)?
            .set_default("bucket", defaults.bucket)?;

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

fn load_stored_credentials() -> Result<Option<StoredCredentials>, FsError> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
    StoredCredentials::from_keyring_password_result(entry.get_password())
}

#[cfg(test)]
mod tests {
    use super::{FsConfig, StoredCredentials};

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
}
