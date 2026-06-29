use thiserror::Error;

#[derive(Error, Debug)]
pub enum FsError {
    #[error("网络请求失败: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("HTTP 请求失败: status={status}, body={body}")]
    HttpStatus { status: u16, body: String },

    #[error("文件操作失败: {0}")]
    FileError(#[from] tokio::io::Error),

    #[error("配置加载失败: {0}")]
    ConfigError(String),

    #[error("认证失败: 请检查 AccessKey/SecretKey 是否正确")]
    AuthFailed,

    #[error("文件不存在: {0}")]
    FileNotFound(String),

    #[error("哈希校验失败: 本地文件与远程文件不一致")]
    HashMismatch,

    #[error("XML 解析失败: {0}")]
    XmlParseError(#[from] serde_xml_rs::Error),

    #[error("密钥存储操作失败: {0}")]
    KeyringError(#[from] keyring::Error),

    #[error("并发许可获取失败: {0}")]
    AcquireError(#[from] tokio::sync::AcquireError),

    #[error("异步任务执行失败: {0}")]
    JoinError(#[from] tokio::task::JoinError),

    #[error("{0}")]
    Other(String),
}

impl From<config::ConfigError> for FsError {
    fn from(err: config::ConfigError) -> Self {
        FsError::ConfigError(err.to_string())
    }
}
