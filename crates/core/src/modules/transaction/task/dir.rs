use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollback,
};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Dir<M: TaskMode> {
    #[serde(rename = "dir.copy")]
    Copy(DirCopy<M>),
    #[serde(rename = "dir.move")]
    Move(DirMove<M>),
    #[serde(rename = "dir.delete")]
    Delete(DirDelete<M>),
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
impl TaskRollback<Forward> for Dir<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Dir::Copy(task) => task.get_rollback_task().await,
            Dir::Move(task) => task.get_rollback_task().await,
            Dir::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollback<Inverse> for Dir<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Dir::Copy(task) => task.get_rollback_task().await,
            Dir::Move(task) => task.get_rollback_task().await,
            Dir::Delete(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct DirCopy<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskRollback<Forward> for DirCopy<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(super::Task::Dir(Dir::Copy(DirCopy {
            task_mode: std::marker::PhantomData,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for DirCopy<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let from_c = self.from.clone();
        let to_c = self.to.clone();
        let handle = tokio::task::spawn_blocking(move || copy(&from_c, &to_c)).await??;
        Ok(ForwardHandle::DirCopy(DirCopyForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct DirCopyForwardHandle {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for DirCopyForwardHandle {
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
impl TaskRollback<Inverse> for DirCopy<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(super::Task::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            })))
        } else {
            Ok(super::Task::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: PathBuf::default(),
                to: PathBuf::default(),
                to_existed_before: None,
            })))
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for DirCopy<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let backup = if self.to_existed_before.unwrap_or(false) {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(InverseHandle::DirCopy(DirCopyInverseHandle {
            to: self.to.clone(),
            backup,
        }))
    }
}

#[derive(Debug)]
pub struct DirCopyInverseHandle {
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for DirCopyInverseHandle {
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct DirMove<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskRollback<Forward> for DirMove<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(super::Task::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.from.clone(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for DirMove<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let from_c = self.from.clone();
        let to_c = self.to.clone();
        let handle = tokio::task::spawn_blocking(move || r#move(&from_c, &to_c)).await??;
        Ok(ForwardHandle::DirMove(DirMoveForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct DirMoveForwardHandle {
    handle: MoveHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for DirMoveForwardHandle {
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
impl TaskRollback<Inverse> for DirMove<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        Ok(super::Task::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.to.clone(),
            to: self.from.clone(),
            to_existed_before: None,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for DirMove<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let backup = if self.to_existed_before.unwrap_or(false) {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(InverseHandle::DirMove(DirMoveInverseHandle {
            from: self.from.clone(),
            to: self.to.clone(),
            backup,
        }))
    }
}

#[derive(Debug)]
pub struct DirMoveInverseHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for DirMoveInverseHandle {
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

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct DirDelete<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    path_existed_before: Option<bool>,
}

#[async_trait]
impl TaskRollback<Forward> for DirDelete<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let path_existed_before = self.path.exists();
        Ok(super::Task::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: Some(path_existed_before),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for DirDelete<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let path_c = self.path.clone();
        let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
        Ok(ForwardHandle::DirDelete(DirDeleteForwardHandle {
            handle,
            path: self.path.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct DirDeleteForwardHandle {
    handle: Option<DeleteHandle>,
    path: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for DirDeleteForwardHandle {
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
impl TaskRollback<Inverse> for DirDelete<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        Ok(super::Task::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: None,
        })))
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for DirDelete<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let backup = if self.path_existed_before.unwrap_or(false) {
            delete(&self.path)
                .with_context(|| format!("Failed to backup directory {}", self.path.display()))?
        } else {
            None
        };
        Ok(InverseHandle::DirDelete(DirDeleteInverseHandle { backup }))
    }
}

#[derive(Debug)]
pub struct DirDeleteInverseHandle {
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for DirDeleteInverseHandle {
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
