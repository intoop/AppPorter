use async_trait::async_trait;
use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use super::{Forward, Inverse, TaskCommit, TaskPrepare};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Dir {
    #[serde(rename = "dir.copy")]
    Copy { from: PathBuf, to: PathBuf },
    #[serde(rename = "dir.move")]
    Move { from: PathBuf, to: PathBuf },
    #[serde(rename = "dir.delete")]
    Delete { path: PathBuf },
}

#[derive(Debug)]
struct CopyCommit {
    handle: CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[derive(Debug)]
struct MoveCommit {
    handle: MoveHandle,
    from: PathBuf,
    to: PathBuf,
}

#[derive(Debug)]
struct DeleteCommit {
    handle: Option<DeleteHandle>,
    path: PathBuf,
}

#[async_trait]
impl TaskPrepare<Forward> for Dir {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Forward>>> {
        match self {
            Dir::Copy { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || copy(&from_c, &to_c)).await??;
                Ok(Box::new(CopyCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            Dir::Move { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || r#move(&from_c, &to_c)).await??;
                Ok(Box::new(MoveCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            Dir::Delete { path } => {
                let path_c = path.clone();
                let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
                Ok(Box::new(DeleteCommit {
                    handle,
                    path: path.clone(),
                }))
            }
        }
    }
}

#[async_trait]
impl TaskCommit<Forward> for CopyCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || {
            self.handle.commit().with_context(|| {
                format!(
                    "Failed to copy directory from {} to {}",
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
impl TaskCommit<Forward> for MoveCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || {
            self.handle.commit().with_context(|| {
                format!(
                    "Failed to move directory from {} to {}",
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
impl TaskCommit<Forward> for DeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            tokio::task::spawn_blocking(move || h.commit())
                .await
                .with_context(|| format!("Failed to delete directory {}", self.path.display()))??;
        }
        Ok(())
    }
}

#[derive(Debug)]
enum InverseCommit {
    Copy {
        to: PathBuf,
        backup: Option<DeleteHandle>,
    },
    Move {
        from: PathBuf,
        to: PathBuf,
        backup: Option<DeleteHandle>,
    },
    Delete {
        backup: Option<DeleteHandle>,
    },
}

#[async_trait]
impl TaskPrepare<Inverse> for Dir {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit<Inverse>>> {
        match self {
            Dir::Copy { to, .. } => {
                let backup = delete(to)
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(Box::new(InverseCommit::Copy {
                    to: to.clone(),
                    backup,
                }))
            }
            Dir::Move { from, to } => {
                let backup = delete(to)
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(Box::new(InverseCommit::Move {
                    from: from.clone(),
                    to: to.clone(),
                    backup,
                }))
            }
            Dir::Delete { path } => {
                let backup = delete(path)
                    .with_context(|| format!("Failed to delete directory {}", path.display()))?;
                Ok(Box::new(InverseCommit::Delete { backup }))
            }
        }
    }
}

#[async_trait]
impl TaskCommit<Inverse> for InverseCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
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
                                format!("Failed to delete directory {}", to_clone.display())
                            })
                        }
                    })
                    .await??;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || {
                        handle.rollback().with_context(|| {
                            format!("Failed to rollback directory {}", path.display())
                        })
                    })
                    .await??;
                }
            }
            InverseCommit::Move { from, to, backup } => {
                if to.exists() {
                    tokio::task::spawn_blocking({
                        let from_clone = from.clone();
                        let to_clone = to.clone();
                        move || {
                            std::fs::rename(to_clone.clone(), from_clone.clone()).with_context(
                                || {
                                    format!(
                                        "Failed to move directory from {} to {}",
                                        to_clone.display(),
                                        from_clone.display()
                                    )
                                },
                            )
                        }
                    })
                    .await??;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || {
                        handle.rollback().with_context(|| {
                            format!("Failed to rollback directory {}", path.display())
                        })
                    })
                    .await??;
                }
            }
            InverseCommit::Delete { backup } => {
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || {
                        handle.rollback().with_context(|| {
                            format!("Failed to rollback directory {}", path.display())
                        })
                    })
                    .await??;
                }
            }
        }
        Ok(())
    }
}
