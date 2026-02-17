use async_trait::async_trait;
use utils::archive;

use super::{
    Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskPrepare, TaskRollback, progress,
};
use crate::{
    prelude::*,
    transaction::task::{TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Archive<M: TaskMode> {
    #[serde(rename = "archive.extract")]
    Extract(ArchiveExtract<M>),
}

#[async_trait]
impl TaskPrepare<Forward> for Archive<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let Archive::Extract(task) = self;
        task.prepare().await
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for Archive<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let Archive::Extract(task) = self;
        task.prepare().await
    }
}

#[async_trait]
impl TaskRollback<Forward> for Archive<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let Archive::Extract(task) = self;
        task.get_rollback_task().await
    }
}

#[async_trait]
impl TaskRollback<Inverse> for Archive<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        let Archive::Extract(task) = self;
        task.get_rollback_task().await
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct ArchiveExtract<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl TaskRollback<Forward> for ArchiveExtract<Forward> {
    async fn get_rollback_task(&self) -> Result<super::Task<Inverse>> {
        let existed_before = self.destination_path.exists();
        Ok(super::Task::Archive(Archive::Extract(ArchiveExtract {
            task_mode: std::marker::PhantomData,
            archive_path: PathBuf::default(),
            destination_path: self.destination_path.clone(),
            password: Some(serde_json::to_string(&existed_before)?),
        })))
    }
}

#[async_trait]
impl TaskPrepare<Forward> for ArchiveExtract<Forward> {
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = archive::extract_all(
            &self.archive_path,
            &self.destination_path,
            &progress::SENDER.get(),
            self.password.as_deref(),
        )
        .await
        .with_context(|| format!("Failed to extract archive {}", self.archive_path.display()))?;
        Ok(ForwardHandle::Archive(ArchiveExtractForwardHandle { handle }))
    }
}

#[derive(Debug)]
pub struct ArchiveExtractForwardHandle {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl TaskCommit<Forward> for ArchiveExtractForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[async_trait]
impl TaskRollback<Inverse> for ArchiveExtract<Inverse> {
    async fn get_rollback_task(&self) -> Result<super::Task<Forward>> {
        let existed_before = self
            .password
            .as_deref()
            .and_then(|s| serde_json::from_str::<bool>(s).ok())
            .unwrap_or(false);

        if existed_before {
            Ok(super::Task::Archive(Archive::Extract(ArchiveExtract {
                task_mode: std::marker::PhantomData,
                archive_path: self.archive_path.clone(),
                destination_path: self.destination_path.clone(),
                password: None,
            })))
        } else {
            Ok(super::Task::Archive(Archive::Extract(ArchiveExtract {
                task_mode: std::marker::PhantomData,
                archive_path: PathBuf::default(),
                destination_path: PathBuf::default(),
                password: None,
            })))
        }
    }
}

#[async_trait]
impl TaskPrepare<Inverse> for ArchiveExtract<Inverse> {
    async fn prepare(&self) -> Result<TaskHandle<Inverse>> {
        let existed_before = self
            .password
            .as_deref()
            .and_then(|s| serde_json::from_str::<bool>(s).ok())
            .unwrap_or(true);
        Ok(InverseHandle::ArchiveExtract(ArchiveExtractInverseHandle {
            existed_before,
            destination_path: self.destination_path.clone(),
        }))
    }
}

#[derive(Debug)]
pub struct ArchiveExtractInverseHandle {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl TaskCommit<Inverse> for ArchiveExtractInverseHandle {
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
