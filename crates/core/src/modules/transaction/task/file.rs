use async_trait::async_trait;
use utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};

use super::{Forward, Inverse, ForwardHandle, InverseHandle, TaskCommit, TaskPrepare};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum File<M: TaskMode> {
    #[serde(rename = "file.copy")]
    Copy(Copy<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for File<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            File::Copy(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for File<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            File::Copy(task) => task.prepare().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Copy<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskPrepare<Forward> for Copy<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Copy {
                task_mode: _,
                from,
                to,
            } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || copy(&from_c, &to_c)).await??;
                Ok(ForwardHandle::FileCopy(CopyForwardHandle {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct CopyForwardHandle {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for CopyForwardHandle {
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

#[async_trait]
impl TaskPrepare<Inverse> for Copy<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Copy {
                task_mode: _, to, ..
            } => {
                let backup = delete(to)
                    .with_context(|| format!("Failed to delete file {}", to.display()))?;
                Ok(InverseHandle::FileCopy(InverseCopyHandle {
                    to: to.clone(),
                    backup,
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct InverseCopyHandle {
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseCopyHandle {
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
