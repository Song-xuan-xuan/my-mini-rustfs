use crate::error::FsError;
use tracing::info;

pub(super) async fn save_key_to_keyring(access_key: &str, secret_key: &str) -> Result<(), FsError> {
    let entry = keyring::Entry::new("my-mini-fs", "rustfs-credentials")?;
    entry.set_password(&format!("{}:{}", access_key, secret_key))?;
    info!("密钥已安全存储到系统密钥环");
    Ok(())
}
