use crate::error::FsError;
use indicatif::{ProgressBar, ProgressStyle};
use sha2::{Digest, Sha256};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, ReadBuf};
use tracing::warn;

const MAX_RETRY_ATTEMPTS: usize = 3;
const RETRY_DELAY: Duration = Duration::from_millis(300);

// 计算文件 SHA256 哈希
pub async fn calculate_file_hash(path: &Path) -> Result<String, FsError> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 4096];

    loop {
        let n = file.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }

    let hash = hasher.finalize();
    Ok(hex::encode(hash))
}

// 创建上传/下载进度条
pub fn create_progress_bar(len: u64) -> ProgressBar {
    let pb = ProgressBar::new(len);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")
            .unwrap()
            .progress_chars("#>-"),
    );
    pb
}

pub struct ProgressReader<R> {
    inner: R,
    pb: ProgressBar,
}

impl<R> ProgressReader<R> {
    pub fn new(inner: R, pb: ProgressBar) -> Self {
        Self { inner, pb }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for ProgressReader<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let filled_before = buf.filled().len();
        let poll = Pin::new(&mut self.inner).poll_read(cx, buf);

        if let Poll::Ready(Ok(())) = &poll {
            let read_len = buf.filled().len().saturating_sub(filled_before);
            self.pb.inc(read_len as u64);
        }

        poll
    }
}

pub fn build_object_key(
    base_dir: &Path,
    file_path: &Path,
    prefix: &str,
) -> Result<String, FsError> {
    let relative = file_path.strip_prefix(base_dir).map_err(|err| {
        FsError::InvalidPath(format!(
            "无法根据目录 {} 构造对象名: {err}",
            base_dir.display()
        ))
    })?;

    let relative_key = relative.to_string_lossy().replace('\\', "/");
    if prefix.is_empty() {
        Ok(relative_key)
    } else {
        Ok(format!("{}/{}", prefix.trim_end_matches('/'), relative_key))
    }
}

pub fn temp_download_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");

    path.with_file_name(format!("{file_name}.part"))
}

pub async fn collect_files_recursively(dir: &Path) -> Result<Vec<PathBuf>, FsError> {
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

    Ok(files)
}

pub async fn retry_operation<T, Fut, Op>(operation_name: &str, operation: Op) -> Result<T, FsError>
where
    Op: FnMut() -> Fut,
    Fut: Future<Output = Result<T, FsError>>,
{
    retry_operation_with_delay(operation_name, RETRY_DELAY, operation).await
}

pub async fn retry_operation_with_delay<T, Fut, Op>(
    operation_name: &str,
    delay: Duration,
    mut operation: Op,
) -> Result<T, FsError>
where
    Op: FnMut() -> Fut,
    Fut: Future<Output = Result<T, FsError>>,
{
    for attempt in 1..=MAX_RETRY_ATTEMPTS {
        match operation().await {
            Ok(value) => return Ok(value),
            Err(err) if attempt < MAX_RETRY_ATTEMPTS => {
                warn!("{} 第 {} 次失败，将重试: {}", operation_name, attempt, err);
                tokio::time::sleep(delay).await;
            }
            Err(err) => return Err(err),
        }
    }

    Err(FsError::Other(format!("{operation_name} 重试状态异常")))
}

#[cfg(test)]
mod tests {
    use super::{ProgressReader, build_object_key, retry_operation_with_delay, temp_download_path};
    use crate::error::FsError;
    use indicatif::ProgressBar;
    use std::path::Path;
    use std::time::Duration;
    use tokio::io::AsyncReadExt;

    #[test]
    fn builds_object_key_with_prefix_from_relative_path() {
        let key = build_object_key(
            Path::new("/tmp/local"),
            Path::new("/tmp/local/img/a.txt"),
            "backup",
        )
        .expect("object key should be built");

        assert_eq!("backup/img/a.txt", key);
    }

    #[test]
    fn builds_object_key_without_prefix() {
        let key = build_object_key(
            Path::new("/tmp/local"),
            Path::new("/tmp/local/img/a.txt"),
            "",
        )
        .expect("object key should be built");

        assert_eq!("img/a.txt", key);
    }

    #[test]
    fn temp_download_path_keeps_original_file_name() {
        let path = temp_download_path(Path::new("/tmp/downloads/hello.txt"));

        assert_eq!(Path::new("/tmp/downloads/hello.txt.part"), path);
    }

    #[tokio::test]
    async fn retries_operation_until_it_succeeds() {
        let mut attempts = 0;
        let result = retry_operation_with_delay("测试操作", Duration::ZERO, || {
            attempts += 1;
            async move {
                if attempts < 3 {
                    Err(FsError::Other("暂时失败".to_string()))
                } else {
                    Ok("ok")
                }
            }
        })
        .await
        .expect("operation should eventually succeed");

        assert_eq!("ok", result);
        assert_eq!(3, attempts);
    }

    #[tokio::test]
    async fn progress_reader_advances_progress_bar() {
        let pb = ProgressBar::hidden();
        let input = tokio::io::BufReader::new(&b"hello"[..]);
        let mut reader = ProgressReader::new(input, pb.clone());
        let mut output = Vec::new();

        reader.read_to_end(&mut output).await.unwrap();

        assert_eq!(b"hello", output.as_slice());
        assert_eq!(5, pb.position());
    }
}
