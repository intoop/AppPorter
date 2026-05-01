use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{Forward, HandleForwardEnum, HandleInverseEnum, Inverse, Task, TaskCommit};
use crate::{
    prelude::*,
    transaction::{
        progress,
        tasks::{Category, CategoryEnum, Handle, Mode},
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Dir<M: Mode> {
    #[serde(rename = "dir.copy")]
    Copy(DirCopy<M>),
    #[serde(rename = "dir.move")]
    Move(DirMove<M>),
    #[serde(rename = "dir.delete")]
    Delete(DirDelete<M>),
}

impl Category<Forward> for Dir<Forward> {
    fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            Dir::Copy(task) => Box::new(task),
            Dir::Move(task) => Box::new(task),
            Dir::Delete(task) => Box::new(task),
        }
    }
}

impl Category<Inverse> for Dir<Inverse> {
    fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            Dir::Copy(task) => Box::new(task),
            Dir::Move(task) => Box::new(task),
            Dir::Delete(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct DirCopy<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl Task<Forward> for DirCopy<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(CategoryEnum::Dir(Dir::Copy(DirCopy {
            task_mode: std::marker::PhantomData,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(HandleForwardEnum::DirCopy(CopyForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct CopyForwardHandle {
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
impl Task<Inverse> for DirCopy<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(CategoryEnum::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            })))
        } else {
            Ok(CategoryEnum::Dir(Dir::Copy(DirCopy {
                task_mode: std::marker::PhantomData,
                from: PathBuf::default(),
                to: PathBuf::default(),
                to_existed_before: None,
            })))
        }
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        let backup = if self.to_existed_before.unwrap_or(false) {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleInverseEnum::DirCopy(CopyInverseHandle {
            to: self.to.clone(),
            backup,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct CopyInverseHandle {
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for CopyInverseHandle {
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
pub(crate) struct DirMove<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl Task<Forward> for DirMove<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(CategoryEnum::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.from.clone(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = r#move(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(HandleForwardEnum::DirMove(MoveForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct MoveForwardHandle {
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
impl Task<Inverse> for DirMove<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        Ok(CategoryEnum::Dir(Dir::Move(DirMove {
            task_mode: std::marker::PhantomData,
            from: self.to.clone(),
            to: self.from.clone(),
            to_existed_before: None,
        })))
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        let backup = if self.to_existed_before.unwrap_or(false) {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleInverseEnum::DirMove(MoveInverseHandle {
            from: self.from.clone(),
            to: self.to.clone(),
            backup,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct MoveInverseHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for MoveInverseHandle {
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
pub(crate) struct DirDelete<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    path_existed_before: Option<bool>,
}

#[async_trait]
impl Task<Forward> for DirDelete<Forward> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let path_existed_before = self.path.exists();
        Ok(CategoryEnum::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: Some(path_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let path_c = self.path.clone();
        let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
        Ok(HandleForwardEnum::DirDelete(DeleteForwardHandle {
            handle,
            path: self.path.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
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
impl Task<Inverse> for DirDelete<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        Ok(CategoryEnum::Dir(Dir::Delete(DirDelete {
            task_mode: std::marker::PhantomData,
            path: self.path.clone(),
            path_existed_before: None,
        })))
    }

    async fn prepare(&self) -> Result<Handle<Inverse>> {
        let backup = if self.path_existed_before.unwrap_or(false) {
            delete(&self.path)
                .with_context(|| format!("Failed to backup directory {}", self.path.display()))?
        } else {
            None
        };
        Ok(HandleInverseEnum::DirDelete(DeleteInverseHandle { backup }))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for DeleteInverseHandle {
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
