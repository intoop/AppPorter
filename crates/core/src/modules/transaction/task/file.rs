use appporter_utils::{
    file::{CopyHandle, copy},
    folder::{DeleteHandle, delete},
};
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum File {
    #[serde(rename = "file.copy")]
    Copy { from: PathBuf, to: PathBuf },
}

#[derive(Debug)]
struct CopyCommit {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit for CopyCommit {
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
impl TaskExecute for File {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            File::Copy { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || copy(&from_c, &to_c)).await??;
                Ok(Box::new(CopyCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
enum InverseCommit {
    Copy {
        to: PathBuf,
        backup: Option<DeleteHandle>,
    },
}

#[async_trait]
impl TaskInverseCommit for InverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            InverseCommit::Copy { to, backup } => {
                if to.exists() {
                    tokio::task::spawn_blocking({
                        let to_clone = to.clone();
                        move || {
                            (if to_clone.is_dir() {
                                std::fs::remove_dir_all(&to_clone)
                            } else {
                                std::fs::remove_file(&to_clone)
                            })
                            .with_context(|| {
                                format!("Failed to delete file {}", to_clone.display())
                            })
                        }
                    })
                    .await??;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || {
                        handle
                            .rollback()
                            .with_context(|| format!("Failed to rollback file {}", path.display()))
                    })
                    .await??;
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for File {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            File::Copy { to, .. } => {
                let backup = delete(to)
                    .with_context(|| format!("Failed to delete file {}", to.display()))?;
                Ok(Box::new(InverseCommit::Copy {
                    to: to.clone(),
                    backup,
                }))
            }
        }
    }
}
