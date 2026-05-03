use utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};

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
pub(crate) enum File {
    #[serde(rename = "file.copy")]
    Copy(FileCopy),
}
impl_task_category!(File { Copy });

#[derive(Debug)]
pub(crate) enum FileHandle {
    CopyForward(Box<CopyForwardHandle>),
    CopyInverse(Box<CopyInverseHandle>),
}
impl_handle_category!(FileHandle {
    CopyForward,
    CopyInverse
});

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct FileCopy {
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
impl Task for FileCopy {
    fn progress(&self) -> bool {
        self.direction.unwrap_or_default() == TaskDirection::Forward
    }

    async fn get_rollback_task(&self) -> Result<TaskList> {
        match self.direction.unwrap_or_default() {
            TaskDirection::Forward => {
                let to_existed_before = self.to.exists();
                Ok(TaskList::File(File::Copy(FileCopy {
                    direction: Some(TaskDirection::Inverse),
                    from: PathBuf::default(),
                    to: self.to.clone(),
                    to_existed_before: Some(to_existed_before),
                })))
            }
            TaskDirection::Inverse => {
                if self.to_existed_before.unwrap_or(false) {
                    Ok(TaskList::File(File::Copy(FileCopy {
                        direction: None,
                        from: self.from.clone(),
                        to: self.to.clone(),
                        to_existed_before: None,
                    })))
                } else {
                    Ok(TaskList::File(File::Copy(FileCopy {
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
                Ok(HandleList::File(FileHandle::CopyForward(Box::from(
                    CopyForwardHandle {
                        handle,
                        from: self.from.clone(),
                        to: self.to.clone(),
                    },
                ))))
            }
            TaskDirection::Inverse => {
                let backup = if self.to_existed_before.unwrap_or(false) {
                    delete(&self.to)
                        .with_context(|| format!("Failed to backup file {}", self.to.display()))?
                } else {
                    None
                };
                Ok(HandleList::File(FileHandle::CopyInverse(Box::from(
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
