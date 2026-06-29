# my-mini-fs

一个基于 RustFS/S3 API 的迷你文件系统命令行客户端。

## 项目定位

`my-mini-fs` 不直接修改 RustFS 内部代码，而是通过 RustFS 暴露的 S3 兼容 API 访问对象存储服务。

```text
用户 -> my-mini-fs CLI -> aws-sdk-s3 -> RustFS S3 API -> RustFS 存储层
```

## 已支持功能

- 创建、列出、删除 bucket
- 上传单个文件，并写入 SHA256 metadata
- 上传时按本地文件读取进度实时推进进度条
- 大文件自动使用 S3 multipart upload
- 下载单个文件，并校验 SHA256 metadata
- 下载时使用 `.part` 临时文件，成功后再替换目标文件
- 下载前自动创建本地父目录
- 按 prefix 列出对象，用对象 key 前缀模拟目录
- 删除单个对象
- 递归并发上传目录
- 查看对象元信息
- 复制对象
- 移动或重命名对象
- 上传时可省略远程对象名，默认使用本地文件名
- 将 Access Key 和 Secret Key 保存到系统 keyring，并在配置加载时作为默认凭据读取
- 对上传、下载、列表操作进行有限重试
- 同步本地目录到远程前缀，远程 hash 相同的对象会跳过

## 配置

默认读取配置文件：

```text
~/.mini-fs/config.toml
```

示例：

```toml
endpoint = "http://127.0.0.1:9000"
access_key = "mycustomaccesskey"
secret_key = "mycustomsecretkey123"
bucket = "my-bucket"
```

也可以用环境变量覆盖：

```bash
export MINI_FS_ENDPOINT="http://127.0.0.1:9000"
export MINI_FS_ACCESS_KEY="mycustomaccesskey"
export MINI_FS_SECRET_KEY="mycustomsecretkey123"
export MINI_FS_BUCKET="my-bucket"
```

命令行参数优先级最高：

```bash
cargo run -- --endpoint http://127.0.0.1:9000 list
```

配置优先级：

```text
命令行参数 > 环境变量 MINI_FS_* > ~/.mini-fs/config.toml > keyring > 默认值
```

## 常用命令

```bash
cargo run -- bucket create my-bucket
cargo run -- bucket list
cargo run -- bucket delete my-bucket

cargo run -- upload ./hello.txt
cargo run -- upload ./hello.txt docs/hello.txt
cargo run -- list
cargo run -- list docs/
cargo run -- download hello.txt ./downloads/hello.txt
cargo run -- stat hello.txt
cargo run -- cp hello.txt hello-copy.txt
cargo run -- mv hello-copy.txt moved/hello.txt
cargo run -- delete hello.txt

cargo run -- upload-dir ./local backup
cargo run -- sync ./local backup
cargo run -- save-key my-access-key my-secret-key
```

## 手动验收示例

如果使用 `~/workspace/rustfs/docker-compose-simple.yml` 启动 RustFS，请先设置匹配的访问凭据：

```bash
export MINI_FS_ENDPOINT="http://127.0.0.1:9000"
export MINI_FS_ACCESS_KEY="accesskey"
export MINI_FS_SECRET_KEY="secretkey"
export MINI_FS_BUCKET="my-bucket"
```

```bash
mkdir -p /tmp/mini-fs-demo/docs
printf 'hello rustfs\n' > /tmp/mini-fs-demo/hello.txt
printf 'nested file\n' > /tmp/mini-fs-demo/docs/nested.txt

cargo run -- bucket create my-bucket
cargo run -- upload /tmp/mini-fs-demo/hello.txt hello.txt
cargo run -- list
cargo run -- download hello.txt /tmp/mini-fs-demo-download/hello.txt
sha256sum /tmp/mini-fs-demo/hello.txt /tmp/mini-fs-demo-download/hello.txt

cargo run -- upload-dir /tmp/mini-fs-demo backup
cargo run -- list backup/
cargo run -- cp hello.txt hello-copy.txt
cargo run -- mv hello-copy.txt moved/hello.txt
cargo run -- stat moved/hello.txt
```

递归上传后，预期能看到：

```text
backup/hello.txt
backup/docs/nested.txt
```

## 开发验证

```bash
cargo fmt
cargo check
cargo test
```
