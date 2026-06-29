# my-mini-fs 开发优化文档

> 目标：把 `my-mini-fs` 从一个基础 S3/RustFS 客户端，逐步打磨成一个结构清晰、功能完整、适合课程展示和后续扩展的迷你文件系统命令行工具。

---

## 0. 项目定位

`my-mini-fs` 不直接修改或嵌入 RustFS 内部代码，而是通过 RustFS 暴露的 **S3 兼容 API** 访问 RustFS 服务。

推荐架构：

```text
用户
 ↓
my-mini-fs CLI
 ↓
aws-sdk-s3
 ↓
RustFS S3 API
 ↓
RustFS 认证 / 桶 / 对象逻辑
 ↓
ECStore 存储层
 ↓
本地磁盘 / 纠删码 / 元数据
```

这意味着：

- `my-mini-fs` 是客户端工具；
- RustFS 是后端对象存储服务；
- 不修改 `/rustfs` 内部代码；
- 通过标准 S3 操作完成上传、下载、列出、删除、复制、移动等功能。

---

## 1. 当前代码状态

当前目录结构大致为：

```text
my-mini-fs/
  Cargo.toml
  src/
    cli.rs
    client.rs
    commands/
      mod.rs
      bucket.rs
      copy.rs
      delete.rs
      upload.rs
      download.rs
      list.rs
      move_object.rs
      multipart_upload.rs
      save_key.rs
      stat.rs
      sync.rs
      upload_dir.rs
    main.rs
    config.rs
    error.rs
    utils.rs
```

当前已支持命令：

```text
bucket      创建、列出、删除 bucket
upload       上传单个文件
download     下载单个文件
list         列出 bucket 内对象，支持 prefix
delete       删除对象
stat         查看对象元信息
cp           复制对象
mv           移动或重命名对象
upload-dir   递归上传目录
save-key     保存密钥到 keyring
sync         同步本地目录到远程前缀
```

当前主要问题：

1. README 已添加，后续可继续补充课程报告内容；
2. bucket 创建/删除/列出命令已添加；
3. `list` 已支持按 prefix 模拟目录；
4. `upload-dir` 已支持递归上传；
5. 下载已改为流式写入；
6. 下载已使用 `.part` 临时文件，失败时不污染目标文件；
7. 下载前已自动创建父目录；
8. 已支持复制、移动、重命名功能；
9. `save-key` 已支持写入 keyring，配置加载时会读取 keyring 作为默认凭据；
10. 已清理当前明显未使用的依赖；
11. 功能模块已按上传、下载、列出、删除等命令拆分，后续仍需继续优化模块内部实现；
12. 已添加基础单元测试，仍建议配合真实 RustFS 做端到端验收。

---

## 2. 优化总路线

建议分三阶段推进。

### 第一阶段：让项目可用、可演示

优先完成基础能力：

1. 添加 `README.md`；
2. 添加 bucket 管理命令；
3. `list` 支持 prefix；
4. 下载改为流式写入；
5. 下载使用 `.part` 临时文件；
6. 下载前自动创建父目录；
7. `upload-dir` 支持递归上传；
8. 清理明显 warning；
9. 保证 `cargo check` 通过。

### 第二阶段：让它更像迷你文件系统

继续增强用户体验：

1. 添加 `stat` 查看对象元信息；
2. 添加 `cp` 复制对象；
3. 添加 `mv` 移动/重命名对象；
4. `upload` 支持省略远程对象名；
5. `upload-dir` 输出成功/失败统计；
6. 增加路径转换相关单元测试。

### 第三阶段：提升可靠性和扩展性

当前完成状态：

1. keyring 读取逻辑已补全；
2. 已对上传、下载、列表操作增加有限重试；
3. 错误类型已按主要命令失败路径做基础细分；
4. 上传进度条已改为真实进度；
5. `sync` 同步命令已添加；
6. 目录上传已支持并发；
7. 已支持大文件分片上传。

---

# 第一阶段详细任务

---

## 任务 1：添加 README.md

### 目标

让项目具备基本说明、启动方式、配置方式和命令示例。

### 文件

新增：

```text
README.md
```

### README 推荐结构

```md
# my-mini-fs

一个基于 RustFS/S3 API 的迷你文件系统命令行客户端。

## 项目定位

my-mini-fs 不直接修改 RustFS 内部代码，而是通过 S3 兼容 API 访问 RustFS。

## 架构

用户 -> my-mini-fs CLI -> aws-sdk-s3 -> RustFS -> ECStore -> 磁盘

## 功能

- 上传文件
- 下载文件
- 列出对象
- 删除对象
- 递归上传目录
- 复制对象
- 移动/重命名对象
- SHA256 完整性校验

## 配置

配置文件路径：

~/.mini-fs/config.toml

示例：

```toml
endpoint = "http://127.0.0.1:9000"
access_key = "mycustomaccesskey"
secret_key = "mycustomsecretkey123"
bucket = "my-bucket"
```

## 使用示例

```bash
cargo run -- bucket create my-bucket
cargo run -- upload ./hello.txt hello.txt
cargo run -- list
cargo run -- download hello.txt ./downloads/hello.txt
cargo run -- delete hello.txt
```
```

### 验证

执行：

```bash
ls README.md
```

确认 README 存在，并且说明了项目定位、配置和常用命令。

---

## 任务 2：添加 bucket 管理命令

### 目标

支持创建、列出、删除 bucket，避免上传前 bucket 不存在。

### 建议命令

```bash
my-mini-fs bucket create my-bucket
my-mini-fs bucket list
my-mini-fs bucket delete my-bucket
```

### 修改文件

```text
src/main.rs
```

### 建议 CLI 结构

在 `Commands` 中加入：

```rust
Bucket {
    #[command(subcommand)]
    command: BucketCommands,
},
```

新增：

```rust
#[derive(Subcommand)]
enum BucketCommands {
    /// 创建 bucket
    Create { bucket: String },

    /// 列出所有 bucket
    List,

    /// 删除 bucket
    Delete { bucket: String },
}
```

### 需要实现的函数

```rust
async fn create_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError>
async fn list_buckets(client: &S3Client) -> Result<(), FsError>
async fn delete_bucket(client: &S3Client, bucket: &str) -> Result<(), FsError>
```

### S3 SDK 对应方法

```rust
client.create_bucket().bucket(bucket).send().await
client.list_buckets().send().await
client.delete_bucket().bucket(bucket).send().await
```

### 验证

```bash
cargo check
cargo run -- bucket create my-bucket
cargo run -- bucket list
```

---

## 任务 3：让 list 支持 prefix

### 目标

支持按对象 key 前缀列出文件，用来模拟目录。

### 当前命令

```bash
my-mini-fs list
```

### 优化后命令

```bash
my-mini-fs list
my-mini-fs list docs/
my-mini-fs list backup/images/
```

### 修改 CLI

当前：

```rust
List,
```

建议改为：

```rust
List {
    /// 远程前缀，用于模拟目录
    prefix: Option<String>,
},
```

### 修改函数签名

当前：

```rust
async fn list_files(client: &S3Client, config: &FsConfig) -> Result<(), FsError>
```

建议改为：

```rust
async fn list_files(
    client: &S3Client,
    config: &FsConfig,
    prefix: Option<&str>,
) -> Result<(), FsError>
```

### 实现思路

```rust
let mut req = client.list_objects_v2().bucket(&config.bucket);

if let Some(prefix) = prefix {
    req = req.prefix(prefix);
}

let response = req.send().await?;
```

### 验证

```bash
cargo run -- list
cargo run -- list docs/
```

---

## 任务 4：下载改为流式写入

### 目标

避免下载大文件时一次性把整个文件读入内存。

### 原问题代码

```rust
let bytes = response
    .body
    .collect()
    .await?
    .into_bytes();

tokio::fs::write(local_path, &bytes).await?;
```

问题：

```text
远程文件多大，内存就可能占用多大。
```

### 优化目标

改成：

```text
远程 body 一块一块读取
每读取一块就写入本地文件
同时更新进度条
同时计算 sha256
```

### 推荐流程

```text
1. get_object 获取响应
2. 获取 content_length 和 metadata hash
3. 创建本地临时文件 xxx.part
4. 循环读取 body chunk
5. 写入临时文件
6. 更新 sha256
7. 更新进度条
8. 校验 hash
9. 校验成功后 rename 临时文件为目标文件
10. 失败时删除临时文件
```

### 需要注意

AWS SDK 的 `ByteStream` 可以逐块读取。实现时可以根据 SDK 实际 API 选择：

```rust
while let Some(bytes) = response.body.try_next().await? {
    file.write_all(&bytes).await?;
}
```

如果 `try_next()` 不可直接用，需要根据编译错误调整为当前 `aws-sdk-s3` 版本支持的 stream 方法。

### 验证

```bash
cargo check
cargo run -- download hello.txt ./downloads/hello.txt
sha256sum ./downloads/hello.txt
```

---

## 任务 5：下载使用 .part 临时文件

### 目标

下载失败或 hash 校验失败时，不污染目标文件。

### 推荐行为

假设目标路径是：

```text
./downloads/hello.txt
```

实际写入：

```text
./downloads/hello.txt.part
```

成功后：

```text
rename ./downloads/hello.txt.part -> ./downloads/hello.txt
```

失败后：

```text
删除 ./downloads/hello.txt.part
```

### 推荐实现

```rust
let target_path = Path::new(local_path);
let temp_path = target_path.with_extension("part");
```

注意：如果原文件有扩展名，`with_extension("part")` 会把 `.txt` 替换成 `.part`。

如果希望保留原名，可以写一个工具函数：

```rust
fn temp_download_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");
    path.with_file_name(format!("{file_name}.part"))
}
```

### 验证

1. 正常下载后不存在 `.part` 文件；
2. 模拟下载失败时只留下或删除 `.part` 文件，不破坏原目标文件。

---

## 任务 6：下载前自动创建父目录

### 目标

支持：

```bash
my-mini-fs download docs/hello.txt ./downloads/docs/hello.txt
```

即使 `./downloads/docs` 不存在，也能自动创建。

### 推荐代码

```rust
let target_path = Path::new(local_path);
if let Some(parent) = target_path.parent() {
    tokio::fs::create_dir_all(parent).await?;
}
```

### 验证

```bash
rm -rf ./downloads
cargo run -- download hello.txt ./downloads/nested/hello.txt
ls ./downloads/nested/hello.txt
```

---

## 任务 7：upload-dir 支持递归上传

### 目标

原 `upload-dir` 只上传一级文件。需要支持子目录递归。

### 示例

本地目录：

```text
local/
  a.txt
  img/
    b.png
```

执行：

```bash
my-mini-fs upload-dir ./local backup
```

远程对象应为：

```text
backup/a.txt
backup/img/b.png
```

### 推荐实现思路

可以写一个函数收集所有文件：

```rust
async fn collect_files(dir: &Path) -> Result<Vec<PathBuf>, FsError>
```

由于 async 递归函数在 Rust 中会比较麻烦，建议用栈迭代：

```rust
let mut stack = vec![dir.to_path_buf()];
let mut files = Vec::new();

while let Some(current_dir) = stack.pop() {
    let mut entries = tokio::fs::read_dir(&current_dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if path.is_dir() {
            stack.push(path);
        } else if path.is_file() {
            files.push(path);
        }
    }
}
```

### object key 转换规则

```text
本地根目录 local/
当前文件 local/img/b.png
相对路径 img/b.png
prefix backup
最终 key backup/img/b.png
```

推荐逻辑：

```rust
let relative = path.strip_prefix(dir)?;
let relative_key = relative.to_string_lossy().replace('\\', "/");
let object_name = if prefix.is_empty() {
    relative_key
} else {
    format!("{}/{}", prefix.trim_end_matches('/'), relative_key)
};
```

### 验证

```bash
mkdir -p /tmp/mini-fs-test/img
echo hello > /tmp/mini-fs-test/a.txt
echo image > /tmp/mini-fs-test/img/b.txt

cargo run -- upload-dir /tmp/mini-fs-test backup
cargo run -- list backup/
```

预期能看到：

```text
backup/a.txt
backup/img/b.txt
```

---

## 任务 8：清理 warning 和明显无用代码

### 目标

让 `cargo check` 尽量干净。

### 当前 warning

当前 `FsError` 中有未使用 variant：

```rust
HttpStatus { status: u16, body: String },
AuthFailed,
```

如果短期不用，可以删除。

### 注意

不要为了消除 warning 加：

```rust
#[allow(dead_code)]
```

除非确实有保留理由。

### 验证

```bash
cargo check
```

目标：无 warning 或只剩明确可接受的 warning。

---

# 第二阶段详细任务

---

## 任务 9：添加 stat 命令

### 目标

查看对象元信息。

### 命令

```bash
my-mini-fs stat hello.txt
```

### 输出示例

```text
Object: hello.txt
Bucket: my-bucket
Size: 1024 bytes
ETag: "..."
Last Modified: ...
SHA256: ...
```

### S3 SDK 方法

```rust
client
    .head_object()
    .bucket(&config.bucket)
    .key(object_name)
    .send()
    .await
```

### 验证

```bash
cargo run -- stat hello.txt
```

---

## 任务 10：添加 cp 命令

### 目标

支持对象复制。

### 命令

```bash
my-mini-fs cp hello.txt hello-copy.txt
```

### 实现方式

S3 copy 需要 copy source：

```text
bucket/source_key
```

推荐：

```rust
let copy_source = format!("{}/{}", config.bucket, source_key);

client
    .copy_object()
    .bucket(&config.bucket)
    .copy_source(copy_source)
    .key(dest_key)
    .send()
    .await
```

### 验证

```bash
cargo run -- upload /tmp/hello.txt hello.txt
cargo run -- cp hello.txt hello-copy.txt
cargo run -- list
```

---

## 任务 11：添加 mv 命令

### 目标

支持移动/重命名对象。

### 命令

```bash
my-mini-fs mv hello-copy.txt moved/hello.txt
```

### 实现方式

S3/RustFS 没有真正的 rename。移动/重命名实际是：

```text
copy source -> destination
delete source
```

### 伪代码

```rust
copy_file(client, config, source_key, dest_key).await?;
delete_file(client, config, source_key).await?;
```

### README 说明

需要写明：

```text
对象存储没有传统文件系统的原子重命名，mv 是通过 copy + delete 实现的。
```

### 验证

```bash
cargo run -- cp hello.txt hello-copy.txt
cargo run -- mv hello-copy.txt moved/hello.txt
cargo run -- list moved/
```

---

## 任务 12：upload 支持省略 object_name

### 目标

支持更简单的上传：

```bash
my-mini-fs upload ./hello.txt
```

默认远程对象名为：

```text
hello.txt
```

也继续支持：

```bash
my-mini-fs upload ./hello.txt docs/hello.txt
```

### CLI 修改

当前：

```rust
Upload {
    local_path: String,
    object_name: String,
}
```

建议改为：

```rust
Upload {
    local_path: String,
    object_name: Option<String>,
}
```

### 默认 object_name 逻辑

```rust
let object_name = match object_name {
    Some(name) => name.clone(),
    None => Path::new(local_path)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| FsError::Other(format!("无法从路径推断对象名: {local_path}")))?
        .to_string(),
};
```

### 验证

```bash
cargo run -- upload /tmp/hello.txt
cargo run -- list
```

---

## 任务 13：upload-dir 输出成功/失败统计

### 目标

避免部分文件失败但命令仍然显示成功。

### 原问题

```rust
if let Err(e) = upload_file(...).await {
    error!("上传 {} 失败: {:?}", local_path, e);
}
```

这会吞掉错误。

### 推荐行为

输出：

```text
目录上传完成：成功 12 个，失败 2 个
```

如果失败数量大于 0，最终返回错误：

```rust
return Err(FsError::Other(format!("目录上传部分失败：成功 {success_count} 个，失败 {fail_count} 个")));
```

### 验证

手动制造一个不可读文件或错误路径，确认命令会报告失败。

---

## 任务 14：添加路径转换单元测试

### 目标

验证递归上传时本地路径到对象 key 的转换逻辑。

### 建议新增函数

可以放在 `utils.rs`：

```rust
pub fn build_object_key(base_dir: &Path, file_path: &Path, prefix: &str) -> Result<String, FsError>
```

### 测试用例

```text
base_dir = /tmp/local
file_path = /tmp/local/img/a.txt
prefix = backup
结果 = backup/img/a.txt
```

### 测试命令

```bash
cargo test
```

---

# 第三阶段详细任务

---

## 任务 15：补全 keyring 读取逻辑（已完成）

### 原问题

`save-key` 只保存密钥：

```rust
entry.set_password(...)
```

`FsConfig::load()` 已读取 keyring，并将其作为低于配置文件和环境变量、高于默认值的凭据来源。

### 优化方向

推荐配置优先级：

```text
命令行参数
  > 环境变量 MINI_FS_*
  > ~/.mini-fs/config.toml
  > keyring
  > 默认值
```

### 简化方案

如果短期不想做完整优先级管理，可以先删除 `save-key`，避免功能误导。

---

## 任务 16：增加重试机制（已完成）

### 目标

对临时网络失败进行自动重试。

### 可重试操作

当前已覆盖：

```text
list
download
upload
```

### 注意

删除操作 `delete` 和移动操作 `mv` 要谨慎重试，避免产生难以理解的副作用。

---

## 任务 17：优化错误类型（已完成）

### 原问题

很多错误统一包成：

```rust
FsError::Other(String)
```

### 当前实现

当前错误类型已保留通用 `Other(String)`，同时对主要命令失败路径做了基础细分：

```rust
UploadFailed(String)
DownloadFailed(String)
ListFailed(String)
DeleteFailed(String)
BucketFailed(String)
CopyFailed(String)
StatFailed(String)
SyncFailed(String)
InvalidPath(String)
InvalidObjectName(String)
```

### 原则

不要过度设计。当前只细分用户最常见的命令失败和路径错误；配置格式、汇总错误和兜底异常仍保留在 `Other(String)`。

---

## 任务 18：上传进度条改为真实进度（已完成）

### 原问题

上传进度条上传完成后一次性推进：

```rust
pb.inc(file_size);
```

### 当前实现

上传请求体现在通过 `ProgressReader -> ReaderStream -> ByteStream::from_body_1_x` 构造。每次读取本地文件块都会推进进度条；重试上传时会先重置进度条位置，避免失败重试导致进度累计失真。

### 优化方向（已落地）

构造一个带进度统计的 async stream，让每读取一块本地文件就更新进度条。

### 优先级

较低。先做好流式下载、递归上传、cp/mv。

---

## 任务 19：添加 sync 命令（已完成）

### 目标

支持本地目录同步到 RustFS：

```bash
my-mini-fs sync ./local backup/
```

### 初版规则

```text
1. 遍历本地文件
2. 计算本地 sha256
3. 查询远程对象 metadata
4. 远程不存在：上传
5. hash 不同：上传覆盖
6. hash 相同：跳过
```

当前实现遵循上述初版规则。若远程元信息查询失败，会尝试上传该文件；上传失败会计入失败统计并在最终返回错误。

### 注意

不要第一阶段就做，复杂度较高。

---

## 任务 20：支持大文件分片上传（已完成）

### 目标

避免大文件上传时单请求过大，并为后续断点续传、并发分片和性能调优留下扩展点。

### 当前实现

超过阈值的大文件会自动走 S3 multipart upload：

```text
create_multipart_upload
upload_part
complete_multipart_upload
```

上传任一分片失败时，会尽力执行 `abort_multipart_upload`，避免在服务端残留未完成上传。

### 当前参数

```text
multipart threshold = 64 MiB
part size = 8 MiB
```

小文件继续走 `put_object`，并复用同一套真实上传进度统计。

### 后续优化

当前分片上传按顺序上传分片。后续如果要进一步优化性能，可以在保持 part number 顺序汇总的前提下增加分片并发。

---

# 推荐代码结构调整

当前 `main.rs` 已经只保留入口和命令分发前的配置加载。功能实现已按命令拆分到 `commands/` 目录。

## 当前拆分方案

```text
src/
  main.rs          # 入口、配置加载、客户端初始化
  cli.rs           # CLI 参数和子命令定义
  client.rs        # S3 client 初始化
  config.rs        # 配置加载
  error.rs         # 错误定义
  utils.rs         # hash、进度条、路径转换、重试
  commands/
    mod.rs              # 命令分发
    bucket.rs           # bucket 管理
    upload.rs           # 单文件上传入口
    multipart_upload.rs # 大文件分片上传细节
    download.rs         # 下载
    list.rs             # 列表
    delete.rs           # 删除
    copy.rs             # 复制
    move_object.rs      # 移动/重命名
    stat.rs             # 元信息查询
    upload_dir.rs       # 递归目录上传
    sync.rs             # 本地到远程同步
    save_key.rs         # keyring 写入
```

后续继续优化时，优先保持这个命令级拆分，不再回退到单个 `operations.rs`。

---

# 推荐开发顺序

建议严格按下面顺序来做：

```text
1. README.md
2. bucket create/list/delete
3. list prefix
4. download 流式写入
5. download .part 临时文件
6. download 自动创建父目录
7. upload-dir 递归上传
8. cp
9. mv
10. stat
11. upload 可省略 object_name
12. upload-dir 成功/失败统计
13. 清理 warning 和无用依赖
14. 添加基础单元测试
15. keyring / sync / 重试 / 并发 / 大文件分片上传已完成，后续可继续做真实性能调优和端到端验收
```

每做完一个任务，都运行：

```bash
cargo check
```

涉及测试时运行：

```bash
cargo test
```

涉及实际 RustFS 服务时，运行手动验证命令。

---

# 手动验收流程建议

当第一、二、三阶段完成后，可以用下面流程整体验证。需要先保证 RustFS S3 API 在 `127.0.0.1:9000` 可访问。

如果使用 `~/workspace/rustfs/docker-compose-simple.yml` 启动 RustFS，请使用该 compose 文件里的默认凭据：

```bash
export MINI_FS_ENDPOINT="http://127.0.0.1:9000"
export MINI_FS_ACCESS_KEY="accesskey"
export MINI_FS_SECRET_KEY="secretkey"
export MINI_FS_BUCKET="my-bucket"
```

## 1. 创建测试文件

```bash
mkdir -p /tmp/mini-fs-demo/docs
printf 'hello rustfs\n' > /tmp/mini-fs-demo/hello.txt
printf 'nested file\n' > /tmp/mini-fs-demo/docs/nested.txt
```

## 2. 创建 bucket

```bash
cargo run -- bucket create my-bucket
```

## 3. 上传单文件

```bash
cargo run -- upload /tmp/mini-fs-demo/hello.txt hello.txt
```

## 4. 列出对象

```bash
cargo run -- list
```

## 5. 下载文件

```bash
cargo run -- download hello.txt /tmp/mini-fs-demo-download/hello.txt
```

## 6. 校验 hash

```bash
sha256sum /tmp/mini-fs-demo/hello.txt /tmp/mini-fs-demo-download/hello.txt
```

## 7. 递归上传目录

```bash
cargo run -- upload-dir /tmp/mini-fs-demo backup
```

## 8. 按 prefix 列出

```bash
cargo run -- list backup/
```

应看到：

```text
backup/hello.txt
backup/docs/nested.txt
```

## 9. 复制对象

```bash
cargo run -- cp hello.txt hello-copy.txt
cargo run -- list
```

## 10. 移动/重命名对象

```bash
cargo run -- mv hello-copy.txt moved/hello.txt
cargo run -- list moved/
```

## 11. 查看对象元信息

```bash
cargo run -- stat moved/hello.txt
```

## 12. 删除对象

```bash
cargo run -- delete moved/hello.txt
```

---

# 注意事项

## 1. 不要修改 RustFS 内部代码

本优化文档只针对：

```text
/home/songxuan/workspace/my-mini-fs
```

不要改：

```text
/home/songxuan/workspace/rustfs
```

## 2. 不要自己手写 S3 签名

继续使用：

```rust
aws-sdk-s3
```

不要用 `reqwest` 手写 AWS Signature V4。

## 3. 不要急着做 FUSE 挂载

当前项目定位是 CLI 客户端，不是内核文件系统或挂载工具。

## 4. 对象存储不是传统文件系统

需要理解：

```text
目录 = key 前缀
重命名 = copy + delete
文件元信息 = object metadata
完整性校验 = sha256 metadata 或 ETag 辅助判断
```

这些都可以写进课程报告。

---

# 最终目标

完成前两阶段后，`my-mini-fs` 应该具备以下能力：

```bash
my-mini-fs bucket create my-bucket
my-mini-fs bucket list
my-mini-fs upload ./hello.txt hello.txt
my-mini-fs download hello.txt ./downloads/hello.txt
my-mini-fs list
my-mini-fs list docs/
my-mini-fs upload-dir ./docs backup/docs
my-mini-fs stat hello.txt
my-mini-fs cp hello.txt hello-copy.txt
my-mini-fs mv hello-copy.txt moved/hello.txt
my-mini-fs delete moved/hello.txt
```

到这个程度，它就已经是一个比较完整的 RustFS 迷你文件系统客户端了。
