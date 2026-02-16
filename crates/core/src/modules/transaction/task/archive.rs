use async_trait::async_trait;
use utils::archive;

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, progress};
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
impl TaskPrepare<Inverse> for Extract<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        match self {
            Extract {
                task_mode: _,
                archive_path: _,
                destination_path,
                password: _,
            } => Ok(InverseHandle::ArchiveExtract(InverseExtractHandle {
                existed_before: destination_path.exists(),
                destination_path: destination_path.clone(),
            })),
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
