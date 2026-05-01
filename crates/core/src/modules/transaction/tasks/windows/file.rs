use async_trait::async_trait;
use utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};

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
pub(crate) enum File<M: Mode> {
    #[serde(rename = "file.copy")]
    Copy(FileCopy<M>),
}

impl Category<Forward> for File<Forward> {
    fn resolve(self) -> Box<dyn Task<Forward>> {
        match self {
            File::Copy(task) => Box::new(task),
        }
    }
}

impl Category<Inverse> for File<Inverse> {
    fn resolve(self) -> Box<dyn Task<Inverse>> {
        match self {
            File::Copy(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct FileCopy<M: Mode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    from: PathBuf,
    to: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    to_existed_before: Option<bool>,
}

#[async_trait]
impl Task<Forward> for FileCopy<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Inverse>> {
        let to_existed_before = self.to.exists();
        Ok(CategoryEnum::File(File::Copy(FileCopy {
            task_mode: std::marker::PhantomData,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        })))
    }

    async fn prepare(&self) -> Result<Handle<Forward>> {
        let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(HandleForwardEnum::FileCopy(CopyForwardHandle {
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
impl Task<Inverse> for FileCopy<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<CategoryEnum<Forward>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(CategoryEnum::File(File::Copy(FileCopy {
                task_mode: std::marker::PhantomData,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            })))
        } else {
            Ok(CategoryEnum::File(File::Copy(FileCopy {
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
                .with_context(|| format!("Failed to backup file {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleInverseEnum::FileCopy(CopyInverseHandle {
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
