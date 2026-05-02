use async_trait::async_trait;
use utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};

use crate::{
    prelude::*,
    transaction::{
        progress,
        tasks::{Forward, Handle, Inverse, Mode, Task, impl_category},
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum File<M: Mode> {
    #[serde(rename = "file.copy")]
    Copy(FileCopy<M>),
}
impl_category!(File<M> { Copy });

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
impl Task for FileCopy<Forward> {
    fn progress(&self) -> bool {
        true
    }

    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        let to_existed_before = self.to.exists();
        Ok(Box::new(FileCopy {
            task_mode: std::marker::PhantomData::<Inverse>,
            from: PathBuf::default(),
            to: self.to.clone(),
            to_existed_before: Some(to_existed_before),
        }))
    }

    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        let handle = copy(&self.from, &self.to, &progress::SENDER.get()).await?;
        Ok(Box::new(CopyForwardHandle {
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

#[async_trait]
impl Task for FileCopy<Inverse> {
    fn progress(&self) -> bool {
        false
    }

    async fn get_rollback_task(&self) -> Result<Box<dyn Task>> {
        if self.to_existed_before.unwrap_or(false) {
            Ok(Box::new(FileCopy {
                task_mode: std::marker::PhantomData::<Forward>,
                from: self.from.clone(),
                to: self.to.clone(),
                to_existed_before: None,
            }))
        } else {
            Ok(Box::new(FileCopy {
                task_mode: std::marker::PhantomData::<Forward>,
                from: PathBuf::default(),
                to: PathBuf::default(),
                to_existed_before: None,
            }))
        }
    }

    async fn prepare(&self) -> Result<Box<dyn Handle>> {
        let backup = if self.to_existed_before.unwrap_or(false) {
            delete(&self.to)
                .with_context(|| format!("Failed to backup file {}", self.to.display()))?
        } else {
            None
        };
        Ok(Box::new(CopyInverseHandle {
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
