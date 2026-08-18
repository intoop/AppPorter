use crate::{
    prelude::*,
    resource::windows::fs::file::Content,
    task::{Handle, HandleKind, Kind, Task, windows::fs::dir},
    transaction::progress::{self, TaskProgressWeight},
};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Copy {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
}
#[async_trait]
impl Kind for Copy {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: file_io_weight(&self.from),
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.to.exists() {
            let backup = dir::take_backup(&self.to)?;
            Ok(Some(Task::FsFileCopy(Self {
                from: backup,
                to: self.to,
            })))
        } else {
            Ok(Some(Task::FsDirDelete(dir::Delete { path: self.to })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let parent_path = self
            .to
            .parent()
            .ok_code(Error::ParentDirectoryUnavailable)?;
        tokio::fs::create_dir_all(parent_path).await?;

        let named_temp = tempfile::NamedTempFile::new_in(parent_path)?;
        let temp_path = named_temp.into_temp_path();

        let total = tokio::fs::metadata(&self.from).await?.len();

        let mut src = tokio::fs::File::open(&self.from).await?;
        let mut dst = tokio::fs::OpenOptions::new()
            .write(true)
            .open(&temp_path)
            .await?;

        let tx = optional_watch::Sender::from(progress::PROGRESS.get_sender()?);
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

        Ok(Handle::FsFileCopy(Box::from(CopyHandle {
            temp_path,
            dest: self.to,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}
#[async_trait]
impl HandleKind for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            self.temp_path.persist(&self.dest)?;
            Ok(())
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Produce {
    pub(crate) content: Option<Content>,
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Produce {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.1,
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.path.exists() {
            let backup = dir::take_backup(&self.path)?;
            Ok(Some(Task::FsFileCopy(Copy {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(Some(Task::FsFileDelete(Delete { path: self.path })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let parent_path = self
            .path
            .parent()
            .ok_code(Error::ParentDirectoryUnavailable)?;
        tokio::fs::create_dir_all(parent_path).await?;

        let temp_path = tempfile::NamedTempFile::new_in(parent_path)?.into_temp_path();

        if let Some(content) = self.content {
            let target = temp_path.to_path_buf();
            tokio::task::spawn_blocking(move || -> Result<()> {
                let vfs = get_vfs(&content.vfs_id)?;
                let mut vfs = vfs.lock().unknown()?;
                let mut src = vfs.open(&content.path)?;
                let mut dst = std::fs::OpenOptions::new().write(true).open(target)?;
                std::io::copy(&mut src, &mut dst)?;
                dst.sync_all()?;
                Ok(())
            })
            .await??;
        }

        Ok(Handle::FsFileProduce(Box::from(ProduceHandle {
            temp_path,
            dest: self.path,
        })))
    }
}

fn get_vfs(_vfs_id: &str) -> Result<Arc<Mutex<dyn crate::provider::vfs::Vfs>>> {
    todo!()
}

#[derive(Debug)]
pub(crate) struct ProduceHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}
#[async_trait]
impl HandleKind for ProduceHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            self.temp_path.persist(&self.dest)?;
            Ok(())
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Delete {
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.04,
            execute: file_io_weight(&self.path),
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.path.exists() {
            let backup = dir::take_backup(&self.path)?;
            Ok(Some(Task::FsFileCopy(Copy {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(None)
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let handle = tokio::task::spawn_blocking(move || -> Result<DeleteHandle> {
            if !self.path.exists() {
                return Ok(DeleteHandle { temp_dir: None });
            }

            let parent_path = self
                .path
                .parent()
                .ok_code(Error::ParentDirectoryUnavailable)?;
            let file_name = self.path.file_name().ok_code(Error::FileNameUnavailable)?;

            let temp_dir = tempfile::Builder::new()
                .prefix(".delete_")
                .tempdir_in(parent_path)?;

            std::fs::rename(&self.path, temp_dir.path().join(file_name))?;

            Ok(DeleteHandle {
                temp_dir: Some(temp_dir),
            })
        })
        .await??;
        Ok(Handle::FsFileDelete(Box::from(handle)))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    temp_dir: Option<tempfile::TempDir>,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(temp_dir) = self.temp_dir {
            tokio::task::spawn_blocking(move || std::fs::remove_dir_all(temp_dir.path())).await??;
        }
        Ok(())
    }
}

fn file_io_weight(path: &Path) -> f64 {
    fn io_weight_for_bytes(bytes: u64) -> f64 {
        const FULL_WEIGHT_BYTES: u32 = 256 * 1024 * 1024;

        let capped_bytes =
            u32::try_from(bytes.min(u64::from(FULL_WEIGHT_BYTES))).unwrap_or(FULL_WEIGHT_BYTES);

        (f64::from(capped_bytes) / f64::from(FULL_WEIGHT_BYTES)).clamp(0.05, 1.0)
    }

    std::fs::metadata(path).map_or(0.1, |metadata| io_weight_for_bytes(metadata.len()))
}
