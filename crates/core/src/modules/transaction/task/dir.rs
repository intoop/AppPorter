use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollbackForward, TaskRollbackInverse};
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

#[async_trait]
impl TaskRollbackForward for Dir<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Dir::Copy(task) => task.get_rollback_task().await,
            Dir::Move(task) => task.get_rollback_task().await,
            Dir::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Dir<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Dir::Copy(task) => task.get_rollback_task().await,
            Dir::Move(task) => task.get_rollback_task().await,
            Dir::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Copy<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskPrepare<Forward> for Copy<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Copy {
                task_mode: _,
                from,
                to,
                to_existed_before: _,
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

#[async_trait]
impl TaskRollbackForward for Copy<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Copy {
                task_mode: _,
                from: _,
                to,
                to_existed_before: _,
            } => {
                let to_existed_before = to.exists();
                Ok(super::Task::Dir(Dir::Copy(Copy {
                    task_mode: std::marker::PhantomData,
                    from: PathBuf::default(),
                    to: to.clone(),
                    to_existed_before: Some(to_existed_before),
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Copy<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Copy {
                task_mode: _,
                from,
                to,
                to_existed_before,
            } => {
                if to_existed_before.unwrap_or(false) {
                    Ok(super::Task::Dir(Dir::Copy(Copy {
                        task_mode: std::marker::PhantomData,
                        from: from.clone(),
                        to: to.clone(),
                        to_existed_before: None,
                    })))
                } else {
                    Ok(super::Task::Dir(Dir::Copy(Copy {
                        task_mode: std::marker::PhantomData,
                        from: PathBuf::default(),
                        to: PathBuf::default(),
                        to_existed_before: None,
                    })))
                }
            }
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Move<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskPrepare<Forward> for Move<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Move {
                task_mode: _,
                from,
                to,
                to_existed_before: _,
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

#[async_trait]
impl TaskRollbackForward for Move<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Move {
                task_mode: _,
                from,
                to,
                to_existed_before: _,
            } => {
                let to_existed_before = to.exists();
                Ok(super::Task::Dir(Dir::Move(Move {
                    task_mode: std::marker::PhantomData,
                    from: from.clone(),
                    to: to.clone(),
                    to_existed_before: Some(to_existed_before),
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Move<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Move {
                task_mode: _,
                from,
                to,
                to_existed_before: _,
            } => {
                Ok(super::Task::Dir(Dir::Move(Move {
                    task_mode: std::marker::PhantomData,
                    from: to.clone(),
                    to: from.clone(),
                    to_existed_before: None,
                })))
            }
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Delete<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    path_existed_before: Option<bool>,
}

#[async_trait]
impl TaskPrepare<Forward> for Delete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Delete {
                task_mode: _,
                path,
                path_existed_before: _,
            } => {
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
impl TaskRollbackForward for Delete<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Delete {
                task_mode: _,
                path,
                path_existed_before: _,
            } => {
                let path_existed_before = path.exists();
                Ok(super::Task::Dir(Dir::Delete(Delete {
                    task_mode: std::marker::PhantomData,
                    path: path.clone(),
                    path_existed_before: Some(path_existed_before),
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Delete<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Delete {
                task_mode: _,
                path,
                path_existed_before: _,
            } => {
                Ok(super::Task::Dir(Dir::Delete(Delete {
                    task_mode: std::marker::PhantomData,
                    path: path.clone(),
                    path_existed_before: None,
                })))
            }
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Copy<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Copy {
                task_mode: _,
                from: _,
                to,
                to_existed_before,
            } => {
                let backup = if to_existed_before.unwrap_or(false) {
                    delete(to)
                        .with_context(|| format!("Failed to backup directory {}", to.display()))?
                } else {
                    None
                };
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
                to_existed_before,
            } => {
                let backup = if to_existed_before.unwrap_or(false) {
                    delete(to)
                        .with_context(|| format!("Failed to backup directory {}", to.display()))?
                } else {
                    None
                };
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
            Delete {
                task_mode: _,
                path,
                path_existed_before,
            } => {
                let backup = if path_existed_before.unwrap_or(false) {
                    delete(path)
                        .with_context(|| format!("Failed to backup directory {}", path.display()))?
                } else {
                    None
                };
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
