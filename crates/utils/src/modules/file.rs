use std::io::Write as _;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::prelude::*;

#[derive(Debug)]
pub struct WriteHandle {
    temp: tempfile::NamedTempFile,
    dest: PathBuf,
}

pub fn write(path: &Path, content: &[u8]) -> Result<WriteHandle> {
    let parent_path = path.parent().context("Invalid path")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent_path).context("File system error")?;

    temp.as_file_mut()
        .write_all(content)
        .context("File system error")?;
    temp.as_file().sync_all().context("File system error")?;

    Ok(WriteHandle {
        temp,
        dest: path.to_path_buf(),
    })
}

impl WriteHandle {
    pub fn commit(self) -> Result<()> {
        self.temp
            .persist(&self.dest)
            .with_context(|| format!("Failed to persist temp file for {}", self.dest.display()))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}

pub async fn copy(from: &Path, to: &Path, tx: &OptionalSender<f32>) -> Result<CopyHandle> {
    let parent_path = to.parent().context("Invalid path")?;
    tokio::fs::create_dir_all(parent_path)
        .await
        .with_context(|| format!("Failed to create directory {}", parent_path.display()))?;

    let named_temp = tempfile::NamedTempFile::new_in(parent_path)
        .with_context(|| format!("Failed to create temp file in {}", parent_path.display()))?;
    let temp_path = named_temp.into_temp_path();

    let total = tokio::fs::metadata(from)
        .await
        .with_context(|| format!("Failed to read metadata for {}", from.display()))?
        .len();

    let mut src = tokio::fs::File::open(from)
        .await
        .with_context(|| format!("Failed to open source file {}", from.display()))?;
    let mut dst = tokio::fs::OpenOptions::new()
        .write(true)
        .open(&temp_path)
        .await
        .context("Failed to open temp file for writing")?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut copied = 0u64;
    let mut last_ratio = u16::MAX;

    loop {
        let n = src
            .read(&mut buf)
            .await
            .context("Failed to read source file")?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .await
            .context("Failed to write to temp file")?;
        copied += n as u64;
        let ratio = if total > 0 {
            u16::try_from((u128::from(copied.min(total)) * 1000) / u128::from(total))
                .unwrap_or(1000)
        } else {
            1000_u16
        };
        if ratio != last_ratio {
            let _ = tx.send(f32::from(ratio) / 10.0).await;
            last_ratio = ratio;
        }
    }

    dst.sync_all().await.context("Failed to sync temp file")?;

    Ok(CopyHandle {
        temp_path,
        dest: to.to_path_buf(),
    })
}

impl CopyHandle {
    pub fn commit(self) -> Result<()> {
        self.temp_path
            .persist(&self.dest)
            .with_context(|| format!("Failed to persist temp path for {}", self.dest.display()))?;
        Ok(())
    }
}
