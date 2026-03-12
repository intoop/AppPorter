use async_trait::async_trait;
use utils::archive;

use super::{Forward, ForwardHandle, Inverse, InverseHandle, TaskCommit, TaskTrait, progress};
use crate::{
    prelude::*,
    transaction::task::{Task, TaskCategory, TaskHandle, TaskMode},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Archive<M: TaskMode> {
    #[serde(rename = "archive.extract")]
    Extract(ArchiveExtract<M>),
}

impl TaskCategory<Forward> for Archive<Forward> {
    fn resolve(self) -> Box<dyn TaskTrait<Forward> + Send> {
        match self {
            Archive::Extract(task) => Box::new(task),
        }
    }
}

impl TaskCategory<Inverse> for Archive<Inverse> {
    fn resolve(self) -> Box<dyn TaskTrait<Inverse> + Send> {
        match self {
            Archive::Extract(task) => Box::new(task),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct ArchiveExtract<M: TaskMode> {
    #[serde(skip)]
    task_mode: std::marker::PhantomData<M>,
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl TaskTrait<Forward> for ArchiveExtract<Forward> {
    fn progress(&self) -> bool {
        true
    }
    async fn get_rollback_task(&self) -> Result<Task<Inverse>> {
        let existed_before = self.destination_path.exists();
        Ok(Task::Archive(Archive::Extract(ArchiveExtract {
            task_mode: std::marker::PhantomData,
            archive_path: PathBuf::default(),
            destination_path: self.destination_path.clone(),
            password: Some(serde_json::to_string(&existed_before)?),
        })))
    }
    async fn prepare(&self) -> Result<TaskHandle<Forward>> {
        let handle = archive::extract_all(
            &self.archive_path,
            &self.destination_path,
            &progress::SENDER.get(),
            self.password.as_deref(),
        )
        .await
        .with_context(|| format!("Failed to extract archive {}", self.archive_path.display()))?;
        Ok(ForwardHandle::ArchiveExtract(ArchiveExtractForwardHandle {
            handle,
        }))
    }
}

#[derive(Debug)]
pub(crate) struct ArchiveExtractForwardHandle {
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
impl TaskTrait<Inverse> for ArchiveExtract<Inverse> {
    fn progress(&self) -> bool {
        false
    }
    async fn get_rollback_task(&self) -> Result<Task<Forward>> {
        let existed_before = self
            .password
            .as_deref()
            .and_then(|s| serde_json::from_str::<bool>(s).ok())
            .unwrap_or(false);

        if existed_before {
            Ok(Task::Archive(Archive::Extract(ArchiveExtract {
                task_mode: std::marker::PhantomData,
                archive_path: self.archive_path.clone(),
                destination_path: self.destination_path.clone(),
                password: None,
            })))
        } else {
            Ok(Task::Archive(Archive::Extract(ArchiveExtract {
                task_mode: std::marker::PhantomData,
                archive_path: PathBuf::default(),
                destination_path: PathBuf::default(),
                password: None,
            })))
        }
    }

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
pub(crate) struct ArchiveExtractInverseHandle {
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
