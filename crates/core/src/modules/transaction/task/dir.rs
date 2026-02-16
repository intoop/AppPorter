use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Dir<M: TaskMode> {
    #[serde(rename = "dir.copy")]
    Copy(Copy<M>),
    #[serde(rename = "dir.move")]
    Move(Move<M>),
    #[serde(rename = "dir.delete")]
    Delete(Delete<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for Dir<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Dir::Copy(task) => task.prepare().await,
            Dir::Move(task) => task.prepare().await,
            Dir::Delete(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Dir<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Dir::Copy(task) => task.prepare().await,
            Dir::Move(task) => task.prepare().await,
            Dir::Delete(task) => task.prepare().await,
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
                Ok(ForwardHandle::DirCopy(CopyForwardHandle {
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
                    "Failed to copy directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Move<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskPrepare<Forward> for Move<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Move {
                task_mode: _,
                from,
                to,
            } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || r#move(&from_c, &to_c)).await??;
                Ok(ForwardHandle::DirMove(MoveForwardHandle {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct MoveForwardHandle {
    handle: MoveHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for MoveForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || {
            self.handle.commit().with_context(|| {
                format!(
                    "Failed to move directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Delete<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    path: PathBuf,
}

#[async_trait]
impl TaskPrepare<Forward> for Delete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Delete { task_mode: _, path } => {
                let path_c = path.clone();
                let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
                Ok(ForwardHandle::DirDelete(DeleteForwardHandle {
                    handle,
                    path: path.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct DeleteForwardHandle {
    handle: Option<DeleteHandle>,
    path: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            tokio::task::spawn_blocking(move || h.commit())
                .await
                .with_context(|| format!("Failed to delete directory {}", self.path.display()))??;
        }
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
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(InverseHandle::DirCopy(InverseCopyHandle {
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
                    .with_context(|| format!("Failed to delete directory {}", to_clone.display()))
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Move<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Move {
                task_mode: _,
                from,
                to,
            } => {
                let backup = delete(to)
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(InverseHandle::DirMove(InverseMoveHandle {
                    from: from.clone(),
                    to: to.clone(),
                    backup,
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct InverseMoveHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseMoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.to.exists() {
            tokio::task::spawn_blocking({
                let from_clone = self.from.clone();
                let to_clone = self.to.clone();
                move || {
                    std::fs::rename(to_clone.clone(), from_clone.clone()).with_context(|| {
                        format!(
                            "Failed to move directory from {} to {}",
                            to_clone.display(),
                            from_clone.display()
                        )
                    })
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Delete<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Delete { task_mode: _, path } => {
                let backup = delete(path)
                    .with_context(|| format!("Failed to delete directory {}", path.display()))?;
                Ok(InverseHandle::DirDelete(InverseDeleteHandle { backup }))
            }
        }
    }
}

#[derive(Debug)]
pub struct InverseDeleteHandle {
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseDeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}
