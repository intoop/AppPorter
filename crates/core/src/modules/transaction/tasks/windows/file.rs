use utils::{file, folder};

use crate::{
    prelude::*,
    transaction::{
        progress::{self, TaskProgressWeight},
        tasks::{Handle, HandleList, Task, TaskList},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FileCopy")]
pub(crate) struct Copy {
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Task for Copy {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: file_io_weight(&self.from),
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::FileCopyInverse(CopyInverse {
            from: self.from,
            to: self.to.clone(),
            to_existed_before: self.to.exists(),
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = file::copy(&self.from, &self.to, &progress::PROGRESS.get_sender()?).await?;
        Ok(HandleList::FileCopy(Box::from(CopyHandle {
            handle,
            from: self.from,
            to: self.to,
        })))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CopyInverse {
    from: PathBuf,
    to: PathBuf,
    to_existed_before: bool,
}

#[async_trait]
impl Task for CopyInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.to_existed_before { 0.03 } else { 0.01 },
            execute: file_io_weight(&self.to).max(0.05),
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        if self.to_existed_before {
            Ok(TaskList::FileCopy(Copy {
                from: self.from,
                to: self.to,
            }))
        } else {
            Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.to_existed_before {
            folder::delete(&self.to)
                .with_context(|| format!("Failed to backup file {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleList::FileCopyInverse(Box::from(CopyInverseHandle {
            to: self.to,
            backup,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyHandle {
    handle: file::CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Handle for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || {
            self.handle.commit().with_context(|| {
                format!(
                    "Failed to copy file from {} to {}",
                    from.display(),
                    to.display()
                )
            })
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct CopyInverseHandle {
    to: PathBuf,
    backup: Option<folder::DeleteHandle>,
}

#[async_trait]
impl Handle for CopyInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.to.exists() {
            tokio::task::spawn_blocking({
                let to_clone = self.to.clone();
                move || {
                    (if to_clone.is_dir() {
                        std::fs::remove_dir_all(&to_clone)
                    } else {
                        std::fs::remove_file(&to_clone)
                    })
                    .with_context(|| format!("Failed to delete file {}", to_clone.display()))
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback file {}", path.display()))
            })
            .await??;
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
