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
    /// 管理 bucket
    Bucket {
        #[command(subcommand)]
        command: BucketCommands,
    },

    /// 上传单个文件
    Upload {
        /// 本地文件路径
        local_path: String,
        /// 远程对象名
        object_name: Option<String>,
    },

    /// 下载单个文件
    Download {
        /// 远程对象名
        object_name: String,
        /// 本地保存路径
        local_path: String,
    },

    /// 列出桶内文件
    List {
        /// 远程前缀，用于模拟目录
        prefix: Option<String>,
    },

    /// 删除单个文件
    Delete {
        /// 远程对象名
        object_name: String,
    },

    /// 查看对象元信息
    Stat {
        /// 远程对象名
        object_name: String,
    },

    /// 复制对象
    #[command(name = "cp")]
    Copy {
        /// 源对象名
        source_key: String,
        /// 目标对象名
        dest_key: String,
    },

    /// 移动或重命名对象
    #[command(name = "mv")]
    Move {
        /// 源对象名
        source_key: String,
        /// 目标对象名
        dest_key: String,
    },

    /// 同步本地目录到远程前缀
    Sync {
        /// 本地文件夹路径
        local_dir: String,
        /// 远程前缀
        prefix: String,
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

#[derive(Subcommand)]
pub enum BucketCommands {
    /// 创建 bucket
    Create { bucket: String },

    /// 列出所有 bucket
    List,

    /// 删除 bucket
    Delete { bucket: String },
}

#[cfg(test)]
mod tests {
    use super::{BucketCommands, Cli, Commands};
    use clap::Parser;

    #[test]
    fn parses_bucket_create_command() {
        let cli = Cli::try_parse_from(["my-mini-fs", "bucket", "create", "demo-bucket"])
            .expect("bucket create command should parse");

        match cli.command {
            Commands::Bucket {
                command: BucketCommands::Create { bucket },
            } => assert_eq!("demo-bucket", bucket),
            _ => panic!("expected bucket create command"),
        }
    }

    #[test]
    fn parses_list_prefix_argument() {
        let cli =
            Cli::try_parse_from(["my-mini-fs", "list", "docs/"]).expect("list prefix should parse");

        match cli.command {
            Commands::List { prefix } => assert_eq!(Some("docs/".to_string()), prefix),
            _ => panic!("expected list command with prefix"),
        }
    }

    #[test]
    fn parses_upload_without_object_name() {
        let cli = Cli::try_parse_from(["my-mini-fs", "upload", "/tmp/hello.txt"])
            .expect("upload without object name should parse");

        match cli.command {
            Commands::Upload {
                local_path,
                object_name,
            } => {
                assert_eq!("/tmp/hello.txt", local_path);
                assert_eq!(None, object_name);
            }
            _ => panic!("expected upload command"),
        }
    }

    #[test]
    fn parses_stat_command() {
        let cli = Cli::try_parse_from(["my-mini-fs", "stat", "hello.txt"])
            .expect("stat command should parse");

        match cli.command {
            Commands::Stat { object_name } => assert_eq!("hello.txt", object_name),
            _ => panic!("expected stat command"),
        }
    }

    #[test]
    fn parses_copy_command() {
        let cli = Cli::try_parse_from(["my-mini-fs", "cp", "hello.txt", "hello-copy.txt"])
            .expect("copy command should parse");

        match cli.command {
            Commands::Copy {
                source_key,
                dest_key,
            } => {
                assert_eq!("hello.txt", source_key);
                assert_eq!("hello-copy.txt", dest_key);
            }
            _ => panic!("expected copy command"),
        }
    }

    #[test]
    fn parses_move_command() {
        let cli = Cli::try_parse_from(["my-mini-fs", "mv", "hello.txt", "moved/hello.txt"])
            .expect("move command should parse");

        match cli.command {
            Commands::Move {
                source_key,
                dest_key,
            } => {
                assert_eq!("hello.txt", source_key);
                assert_eq!("moved/hello.txt", dest_key);
            }
            _ => panic!("expected move command"),
        }
    }

    #[test]
    fn parses_sync_command() {
        let cli = Cli::try_parse_from(["my-mini-fs", "sync", "./local", "backup"])
            .expect("sync command should parse");

        match cli.command {
            Commands::Sync { local_dir, prefix } => {
                assert_eq!("./local", local_dir);
                assert_eq!("backup", prefix);
            }
            _ => panic!("expected sync command"),
        }
    }
}
