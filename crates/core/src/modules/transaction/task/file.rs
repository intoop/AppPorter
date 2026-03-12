use async_trait::async_trait;
use utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};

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
pub(crate) enum File<M: TaskMode> {
    #[serde(rename = "file.copy")]
    Copy(FileCopy<M>),
}

impl TaskCategory<Forward> for File<Forward> {
    fn resolve(self) -> Box<dyn TaskTrait<Forward> + Send> {
        match self {
            File::Copy(task) => Box::new(task),
        }
    }
}

impl TaskCategory<Inverse> for File<Inverse> {
    fn resolve(self) -> Box<dyn TaskTrait<Inverse> + Send> {
        match self {
            File::Copy(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct FileCopy<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl TaskTrait<Forward> for FileCopy<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(Task::File(File::Copy(FileCopy {
            task_mode: std::marker::PhantomData,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(ForwardHandle::FileCopy(FileCopyForwardHandle {
            handle,
            from: self.from.clone(),
            to: self.to.clone(),
        }))
    }
}

#[derive(Debug)]
pub(crate) struct FileCopyForwardHandle {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit<Forward> for FileCopyForwardHandle {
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
impl TaskTrait<Inverse> for FileCopy<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(Task::File(File::Copy(FileCopy {
                task_mode: std::marker::PhantomData,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            })))
        } else {
            Ok(Task::File(File::Copy(FileCopy {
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
                .with_context(|| format!("Failed to backup file {}", self.to.display()))?
        } else {
            None
        };
        Ok(InverseHandle::FileCopy(FileCopyInverseHandle {
            to: self.to.clone(),
            backup,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct FileCopyInverseHandle {
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl TaskCommit<Inverse> for FileCopyInverseHandle {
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
