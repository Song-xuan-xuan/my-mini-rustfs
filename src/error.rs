use thiserror::Error;

#[derive(Error, Debug)]
pub enum FsError {
    #[error("文件操作失败: {0}")]
    FileError(#[from] tokio::io::Error),

    #[error("配置加载失败: {0}")]
    ConfigError(String),

    #[error("文件不存在: {0}")]
    FileNotFound(String),

    #[error("哈希校验失败: 本地文件与远程文件不一致")]
    HashMismatch,

    #[error("密钥存储操作失败: {0}")]
    KeyringError(#[from] keyring::Error),

    #[error("上传失败: {0}")]
    UploadFailed(String),

    #[error("下载失败: {0}")]
    DownloadFailed(String),

    #[error("列表失败: {0}")]
    ListFailed(String),

    #[error("删除失败: {0}")]
    DeleteFailed(String),

    #[error("bucket 操作失败: {0}")]
    BucketFailed(String),

    #[error("复制失败: {0}")]
    CopyFailed(String),

    #[error("获取对象元信息失败: {0}")]
    StatFailed(String),

    #[error("同步失败: {0}")]
    SyncFailed(String),

    #[error("路径无效: {0}")]
    InvalidPath(String),

    #[error("对象名无效: {0}")]
    InvalidObjectName(String),

    #[error("{0}")]
    Other(String),
}

impl From<config::ConfigError> for FsError {
    fn from(err: config::ConfigError) -> Self {
        FsError::ConfigError(err.to_string())
    }
}
