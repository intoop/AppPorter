use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use crate::{
    prelude::*,
    transaction::{
        progress,
        tasks::{
            TaskList, Handle, Task, TaskDirection, HandleList, impl_task_category,
            impl_handle_category,
        },
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Dir {
    #[serde(rename = "dir.copy")]
    Copy(DirCopy),
    #[serde(rename = "dir.move")]
    Move(DirMove),
    #[serde(rename = "dir.delete")]
    Delete(DirDelete),
}
impl_task_category!(Dir { Copy, Move, Delete });

#[derive(Debug)]
pub(crate) enum DirHandle {
    CopyForward(Box<CopyForwardHandle>),
    CopyInverse(Box<CopyInverseHandle>),
    MoveForward(Box<MoveForwardHandle>),
    MoveInverse(Box<MoveInverseHandle>),
    DeleteForward(Box<DeleteForwardHandle>),
    DeleteInverse(Box<DeleteInverseHandle>),
}
impl_handle_category!(DirHandle {
    CopyForward,
    CopyInverse,
    MoveForward,
    MoveInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct DirCopy {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl Task for DirCopy {
    fn progress(&self) -> bool {
        self.direction.unwrap_or_default() == TaskDirection::Forward
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let to_existed_before = self.to.exists();
                Ok(TaskList::Dir(Dir::Copy(DirCopy {
                    direction: Some(TaskDirection::Inverse),
                    from: PathBuf::default(),
                    to: self.to.clone(),
                    to_existed_before: Some(to_existed_before),
                })))
            }
            TaskDirection::Inverse => {
                if self.to_existed_before.unwrap_or(false) {
                    Ok(TaskList::Dir(Dir::Copy(DirCopy {
                        direction: None,
                        from: self.from.clone(),
                        to: self.to.clone(),
                        to_existed_before: None,
                    })))
                } else {
                    Ok(TaskList::Dir(Dir::Copy(DirCopy {
                        direction: None,
                        from: PathBuf::default(),
                        to: PathBuf::default(),
                        to_existed_before: None,
                    })))
                }
            }
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
                Ok(HandleList::Dir(DirHandle::CopyForward(Box::from(
                    CopyForwardHandle {
                        handle,
                        from: self.from.clone(),
                        to: self.to.clone(),
                    },
                ))))
            }
            TaskDirection::Inverse => {
                let backup = if self.to_existed_before.unwrap_or(false) {
                    delete(&self.to).with_context(|| {
                        format!("Failed to backup directory {}", self.to.display())
                    })?
                } else {
                    None
                };
                Ok(HandleList::Dir(DirHandle::CopyInverse(Box::from(
                    CopyInverseHandle {
                        to: self.to.clone(),
                        backup,
                    },
                ))))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct CopyForwardHandle {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Handle for CopyForwardHandle {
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

#[derive(Debug)]
pub(crate) struct CopyInverseHandle {
    to: PathBuf,
    backup: Option<DeleteHandle>,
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
pub(crate) struct DirMove {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl Task for DirMove {
    fn progress(&self) -> bool {
        self.direction.unwrap_or_default() == TaskDirection::Forward
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let to_existed_before = self.to.exists();
                Ok(TaskList::Dir(Dir::Move(DirMove {
                    direction: Some(TaskDirection::Inverse),
                    from: self.from.clone(),
                    to: self.to.clone(),
                    to_existed_before: Some(to_existed_before),
                })))
            }
            TaskDirection::Inverse => Ok(TaskList::Dir(Dir::Move(DirMove {
                direction: None,
                from: self.to.clone(),
                to: self.from.clone(),
                to_existed_before: None,
            }))),
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let handle = r#move(&self.from, &self.to, &progress::SENDER.get()).await?;
                Ok(HandleList::Dir(DirHandle::MoveForward(Box::from(
                    MoveForwardHandle {
                        handle,
                        from: self.from.clone(),
                        to: self.to.clone(),
                    },
                ))))
            }
            TaskDirection::Inverse => {
                let backup = if self.to_existed_before.unwrap_or(false) {
                    delete(&self.to).with_context(|| {
                        format!("Failed to backup directory {}", self.to.display())
                    })?
                } else {
                    None
                };
                Ok(HandleList::Dir(DirHandle::MoveInverse(Box::from(
                    MoveInverseHandle {
                        from: self.from.clone(),
                        to: self.to.clone(),
                        backup,
                    },
                ))))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct MoveForwardHandle {
    handle: MoveHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Handle for MoveForwardHandle {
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

#[derive(Debug)]
pub(crate) struct MoveInverseHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl Handle for MoveInverseHandle {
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
pub(crate) struct DirDelete {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    direction: Option<TaskDirection>,
    path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    path_existed_before: Option<bool>,
}

#[async_trait]
impl Task for DirDelete {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let path_existed_before = self.path.exists();
                Ok(TaskList::Dir(Dir::Delete(DirDelete {
                    direction: Some(TaskDirection::Inverse),
                    path: self.path.clone(),
                    path_existed_before: Some(path_existed_before),
                })))
            }
            TaskDirection::Inverse => Ok(TaskList::Dir(Dir::Delete(DirDelete {
                direction: None,
                path: self.path.clone(),
                path_existed_before: None,
            }))),
        }
    }

    async fn prepare(&self) -> Result<HandleList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let path_c = self.path.clone();
                let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
                Ok(HandleList::Dir(DirHandle::DeleteForward(Box::from(
                    DeleteForwardHandle {
                        handle,
                        path: self.path.clone(),
                    },
                ))))
            }
            TaskDirection::Inverse => {
                let backup = if self.path_existed_before.unwrap_or(false) {
                    delete(&self.path).with_context(|| {
                        format!("Failed to backup directory {}", self.path.display())
                    })?
                } else {
                    None
                };
                Ok(HandleList::Dir(DirHandle::DeleteInverse(Box::from(
                    DeleteInverseHandle { backup },
                ))))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: Option<DeleteHandle>,
    path: PathBuf,
}

#[async_trait]
impl Handle for DeleteForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            tokio::task::spawn_blocking(move || h.commit())
                .await
                .with_context(|| format!("Failed to delete directory {}", self.path.display()))??;
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl Handle for DeleteInverseHandle {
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
