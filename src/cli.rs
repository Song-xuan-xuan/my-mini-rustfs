use crate::config::FsConfig;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "my-mini-fs")]
#[command(about = "一个基于 RustFS 的高可靠迷你文件系统客户端", long_about = None)]
#[command(author, version)]
pub struct Cli {
    /// RustFS 服务地址（优先级高于配置文件）
    #[arg(long)]
    endpoint: Option<String>,

    /// Access Key（优先级高于配置文件）
    #[arg(long)]
    access_key: Option<String>,

    /// Secret Key（优先级高于配置文件）
    #[arg(long)]
    secret_key: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

impl Cli {
    pub fn apply_overrides(&self, config: &mut FsConfig) {
        if let Some(endpoint) = &self.endpoint {
            config.endpoint = endpoint.clone();
        }
        if let Some(access_key) = &self.access_key {
            config.access_key = access_key.clone();
        }
        if let Some(secret_key) = &self.secret_key {
            config.secret_key = secret_key.clone();
        }
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// 上传单个文件
    Upload {
        /// 本地文件路径
        local_path: String,
        /// 远程对象名
        object_name: String,
    },

    /// 下载单个文件
    Download {
        /// 远程对象名
        object_name: String,
        /// 本地保存路径
        local_path: String,
    },

    /// 列出桶内所有文件
    List,

    /// 删除单个文件
    Delete {
        /// 远程对象名
        object_name: String,
    },

    /// 批量上传文件夹
    UploadDir {
        /// 本地文件夹路径
        local_dir: String,
        /// 远程前缀（可选）
        #[arg(default_value = "")]
        prefix: String,
    },

    /// 安全存储密钥到系统密钥环
    SaveKey {
        /// Access Key
        access_key: String,
        /// Secret Key
        secret_key: String,
    },
}
