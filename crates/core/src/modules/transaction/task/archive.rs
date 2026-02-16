use async_trait::async_trait;
use utils::archive;

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollbackForward, TaskRollbackInverse, progress};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Archive<M: TaskMode> {
    #[serde(rename = "archive.extract")]
    Extract(Extract<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for Archive<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Archive::Extract(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Archive<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Archive::Extract(task) => task.prepare().await,
        }
    }
}

#[async_trait]
impl TaskRollbackForward for Archive<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Archive::Extract(task) => task.get_rollback_task().await,
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Archive<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Archive::Extract(task) => task.get_rollback_task().await,
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
struct Extract<M: TaskMode> {
    task_mode: std::marker::PhantomData<M>,
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl TaskPrepare<Forward> for Extract<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        match self {
            Extract {
                task_mode: _,
                archive_path,
                destination_path,
                password,
            } => {
                let handle = archive::extract_all(
                    archive_path,
                    destination_path,
                    &progress::SENDER.get(),
                    password.as_deref(),
                )
                .await
                .with_context(|| format!("Failed to extract archive {}", archive_path.display()))?;
                Ok(ForwardHandle::Archive(ForwardExtractHandle { handle }))
            }
        }
    }
}

#[derive(Debug)]
pub struct ForwardExtractHandle {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl TaskCommit<Forward> for ForwardExtractHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[async_trait]
impl TaskRollbackForward for Extract<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        match self {
            Extract {
                task_mode: _,
                archive_path: _,
                destination_path,
                password: _,
            } => {
                let existed_before = destination_path.exists();
                Ok(super::Task::Archive(Archive::Extract(Extract {
                    task_mode: std::marker::PhantomData,
                    archive_path: PathBuf::default(),
                    destination_path: destination_path.clone(),
                    password: Some(serde_json::to_string(&existed_before)?),
                })))
            }
        }
    }
}

#[async_trait]
impl TaskRollbackInverse for Extract<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        match self {
            Extract {
                task_mode: _,
                archive_path,
                destination_path,
                password,
            } => {
                let existed_before = password
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<bool>(s).ok())
                    .unwrap_or(false);

                if existed_before {
                    Ok(super::Task::Archive(Archive::Extract(Extract {
                        task_mode: std::marker::PhantomData,
                        archive_path: archive_path.clone(),
                        destination_path: destination_path.clone(),
                        password: None,
                    })))
                } else {
                    Ok(super::Task::Archive(Archive::Extract(Extract {
                        task_mode: std::marker::PhantomData,
                        archive_path: PathBuf::default(),
                        destination_path: PathBuf::default(),
                        password: None,
                    })))
                }
            }
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Extract<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Extract {
                task_mode: _,
                archive_path: _,
                destination_path,
                password,
            } => {
                let existed_before = password
                    .as_deref()
                    .and_then(|s| serde_json::from_str::<bool>(s).ok())
                    .unwrap_or(true);
                Ok(InverseHandle::ArchiveExtract(InverseExtractHandle {
                    existed_before,
                    destination_path: destination_path.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
pub struct InverseExtractHandle {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl TaskCommit<Inverse> for InverseExtractHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if !self.existed_before && self.destination_path.exists() {
            let path = self.destination_path.clone();
            tokio::task::spawn_blocking(move || {
                (if path.is_dir() {
                    std::fs::remove_dir_all(&path)
                } else {
                    std::fs::remove_file(&path)
                })
                .with_context(|| format!("Failed to delete directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}
