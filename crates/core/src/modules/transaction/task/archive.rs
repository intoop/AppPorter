use appporter_utils::{archive, atomic_fs};
use async_trait::async_trait;

use super::{
    TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute, TransactionError,
    TransactionResult, progress,
};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ArchiveTask {
    Extract {
        archive_path: PathBuf,
        destination_path: PathBuf,
        password: Option<String>,
    },
}

#[derive(Debug)]
struct ArchiveCommit {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl TaskCommit for ArchiveCommit {
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        archive::extract_commit(self.handle)
            .await
            .map_err(|source| TransactionError::ExtractArchive {
                path: PathBuf::new(), // TODO: improve error reporting
                source,
            })?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for ArchiveTask {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>> {
        match self {
            ArchiveTask::Extract {
                archive_path,
                destination_path,
                password,
            } => {
                let handle = archive::extract_prepare(
                    archive_path,
                    destination_path,
                    &progress::SENDER.get(),
                    password.as_deref(),
                )
                .await
                .map_err(|source| TransactionError::ExtractArchive {
                    path: archive_path.clone(),
                    source,
                })?;
                Ok(Box::new(ArchiveCommit { handle }))
            }
        }
    }
}

#[derive(Debug)]
struct ArchiveInverseCommit {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl TaskInverseCommit for ArchiveInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> TransactionResult<()> {
        if !self.existed_before && self.destination_path.exists() {
            tokio::task::spawn_blocking({
                let path = self.destination_path.clone();
                move || {
                    if path.is_dir() {
                        std::fs::remove_dir_all(&path)
                    } else {
                        std::fs::remove_file(&path)
                    }
                }
            })
            .await
            .map_err(|e| TransactionError::DeleteDir {
                path: self.destination_path.clone(),
                source: atomic_fs::AtomicFsError::Join(e),
            })?
            .map_err(|e| TransactionError::DeleteDir {
                path: self.destination_path.clone(),
                source: atomic_fs::AtomicFsError::Io(e),
            })?;
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for ArchiveTask {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>> {
        match self {
            ArchiveTask::Extract {
                destination_path, ..
            } => Ok(Box::new(ArchiveInverseCommit {
                existed_before: destination_path.exists(),
                destination_path: destination_path.clone(),
            })),
        }
    }
}
