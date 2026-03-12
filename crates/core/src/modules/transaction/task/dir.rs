use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskTrait};
use crate::{
    prelude::*,
    transaction::{
        progress,
        task::{Task, TaskCategory, TaskHandle, TaskMode},
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Dir<M: TaskMode> {
    #[serde(rename = "dir.copy")]
    Copy(DirCopy<M>),
    #[serde(rename = "dir.move")]
    Move(DirMove<M>),
    #[serde(rename = "dir.delete")]
    Delete(DirDelete<M>),
}

impl TaskCategory<Forward> for Dir<Forward> {
    fn resolve(self) -> Box<dyn TaskTrait<Forward> + Send> {
        match self {
            Dir::Copy(task) => Box::new(task),
            Dir::Move(task) => Box::new(task),
            Dir::Delete(task) => Box::new(task),
        }
    }
}

impl TaskCategory<Inverse> for Dir<Inverse> {
    fn resolve(self) -> Box<dyn TaskTrait<Inverse> + Send> {
        match self {
            Dir::Copy(task) => Box::new(task),
            Dir::Move(task) => Box::new(task),
            Dir::Delete(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct DirCopy<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskTrait<Forward> for DirCopy<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(Task::Dir(Dir::Copy(DirCopy {
            task_mode: std::marker::PhantomData,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(ForwardHandle::DirCopy(DirCopyForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct DirCopyForwardHandle {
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
impl TaskTrait<Inverse> for DirCopy<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(Task::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            })))
        } else {
            Ok(Task::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: PathBuf::default(),
                to: PathBuf::default(),
                to_existed_before: None,
            })))
        }
    }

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
pub(crate) struct DirCopyInverseHandle {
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
pub(crate) struct DirMove<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskTrait<Forward> for DirMove<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(Task::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.from.clone(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = r#move(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(ForwardHandle::DirMove(DirMoveForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct DirMoveForwardHandle {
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
impl TaskTrait<Inverse> for DirMove<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        Ok(Task::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.to.clone(),
            to: self.from.clone(),
            to_existed_before: None,
        })))
    }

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
pub(crate) struct DirMoveInverseHandle {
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
pub(crate) struct DirDelete<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    path_existed_before: Option<bool>,
}

#[async_trait]
impl TaskTrait<Forward> for DirDelete<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        let path_existed_before = self.path.exists();
        Ok(Task::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: Some(path_existed_before),
        })))
    }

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
pub(crate) struct DirDeleteForwardHandle {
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
impl TaskTrait<Inverse> for DirDelete<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        Ok(Task::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: None,
        })))
    }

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
pub(crate) struct DirDeleteInverseHandle {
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
