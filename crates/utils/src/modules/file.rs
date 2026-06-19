use std::io::Write as _;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::prelude::*;

#[derive(Debug)]
pub struct WriteHandle {
    temp: tempfile::NamedTempFile,
    dest: PathBuf,
}

#[tracing::instrument(skip(content), err)]
pub fn write(path: &Path, content: &[u8]) -> Result<WriteHandle> {
    let parent_path = path
        .parent()
        .ok_code(UtilsError::ParentDirectoryUnavailable)?;
    let mut temp = tempfile::NamedTempFile::new_in(parent_path)?;

    temp.as_file_mut().write_all(content)?;
    temp.as_file().sync_all()?;

    Ok(WriteHandle {
        temp,
        dest: path.to_path_buf(),
    })
}

impl WriteHandle {
    #[tracing::instrument(skip(self), err)]
    pub fn commit(self) -> Result<()> {
        self.temp.persist(&self.dest)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}

#[tracing::instrument(skip(tx), err)]
pub async fn copy(from: &Path, to: &Path, tx: &optional_watch::Sender<f64>) -> Result<CopyHandle> {
    let parent_path = to
        .parent()
        .ok_code(UtilsError::ParentDirectoryUnavailable)?;
    tokio::fs::create_dir_all(parent_path).await?;

    let named_temp = tempfile::NamedTempFile::new_in(parent_path)?;
    let temp_path = named_temp.into_temp_path();

    let total = tokio::fs::metadata(from).await?.len();

    let mut src = tokio::fs::File::open(from).await?;
    let mut dst = tokio::fs::OpenOptions::new()
        .write(true)
        .open(&temp_path)
        .await?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut copied = 0u64;
    let mut last_ratio = u16::MAX;

    loop {
        let n = src.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n]).await?;
        copied += n as u64;
        let ratio = if total > 0 {
            u16::try_from((u128::from(copied.min(total)) * 1000) / u128::from(total))
                .unwrap_or(1000)
        } else {
            1000_u16
        };
        if ratio != last_ratio {
            tx.send(f64::from(ratio) / 10.0);
            last_ratio = ratio;
        }
    }

    dst.sync_all().await?;

    Ok(CopyHandle {
        temp_path,
        dest: to.to_path_buf(),
    })
}

impl CopyHandle {
    #[tracing::instrument(skip(self), err)]
    pub fn commit(self) -> Result<()> {
        self.temp_path.persist(&self.dest)?;
        Ok(())
    }
}
