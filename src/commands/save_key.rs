use crate::config::{KEYRING_ACCOUNT, KEYRING_SERVICE, StoredCredentials};
use crate::error::FsError;
use tracing::info;

pub(super) async fn save_key_to_keyring(access_key: &str, secret_key: &str) -> Result<(), FsError> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
    let credentials = StoredCredentials::new(access_key, secret_key);
    entry.set_password(&credentials.to_keyring_value())?;
    info!("密钥已安全存储到系统密钥环");
    Ok(())
}
