use appporter_utils::atomic_fs;
use async_trait::async_trait;

use super::{TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Dir {
    #[serde(rename = "dir.copy")]
    Copy { from: PathBuf, to: PathBuf },
    #[serde(rename = "dir.copy_file")]
    CopyFile { from: PathBuf, to: PathBuf },
    #[serde(rename = "dir.move")]
    Move { from: PathBuf, to: PathBuf },
    #[serde(rename = "dir.delete")]
    Delete { path: PathBuf },
}

#[derive(Debug)]
struct DirCopyCommit {
    handle: atomic_fs::CopyDirHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit for DirCopyCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || atomic_fs::copy_dir_commit(self.handle))
            .await
            .with_context(|| {
                format!(
                    "Failed to copy directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })?
            .with_context(|| {
                format!(
                    "Failed to copy directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })?;
        Ok(())
    }
}

#[derive(Debug)]
struct FileCopyCommit {
    handle: atomic_fs::CopyHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit for FileCopyCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || atomic_fs::copy_commit(self.handle))
            .await
            .with_context(|| {
                format!(
                    "Failed to copy file from {} to {}",
                    from.display(),
                    to.display()
                )
            })?
            .with_context(|| {
                format!(
                    "Failed to copy file from {} to {}",
                    from.display(),
                    to.display()
                )
            })?;
        Ok(())
    }
}

#[derive(Debug)]
struct DirMoveCommit {
    handle: atomic_fs::MoveDirHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl TaskCommit for DirMoveCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || atomic_fs::move_dir_commit(self.handle))
            .await
            .with_context(|| {
                format!(
                    "Failed to move directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })?
            .with_context(|| {
                format!(
                    "Failed to move directory from {} to {}",
                    from.display(),
                    to.display()
                )
            })?;
        Ok(())
    }
}

#[derive(Debug)]
struct DirDeleteCommit {
    handle: Option<atomic_fs::DeleteDirHandle>,
    path: PathBuf,
}

#[async_trait]
impl TaskCommit for DirDeleteCommit {
    async fn commit(self: Box<Self>) -> Result<()> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || atomic_fs::delete_dir_commit(self.handle))
            .await
            .with_context(|| format!("Failed to delete directory {}", path.display()))?
            .with_context(|| format!("Failed to delete directory {}", path.display()))?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for Dir {
    async fn prepare(&self) -> Result<Box<dyn TaskCommit>> {
        match self {
            Dir::Copy { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || {
                    atomic_fs::copy_dir_prepare(&from_c, &to_c)
                })
                .await
                .with_context(|| {
                    format!(
                        "Failed to copy directory from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?
                .with_context(|| {
                    format!(
                        "Failed to copy directory from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?;
                Ok(Box::new(DirCopyCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            Dir::CopyFile { from, to } => {
                println!("Preparing to copy file from {} to {}", from.display(), to.display());
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || {
                    println!("Inside spawn_blocking, calling copy_prepare");
                    let result = atomic_fs::copy_prepare(&from_c, &to_c);
                    if let Err(e) = &result {
                        println!("copy_prepare failed: {:?}", e);
                    } else {
                        println!("copy_prepare succeeded");
                    }
                    result
                })
                .await
                .with_context(|| {
                    format!(
                        "Failed to copy file from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?
                .with_context(|| {
                    format!(
                        "Failed to copy file from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?;
                println!("FileCopyCommit handle created successfully");
                Ok(Box::new(FileCopyCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            Dir::Move { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || {
                    atomic_fs::move_dir_prepare(&from_c, &to_c)
                })
                .await
                .with_context(|| {
                    format!(
                        "Failed to move directory from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?
                .with_context(|| {
                    format!(
                        "Failed to move directory from {} to {}",
                        from.display(),
                        to.display()
                    )
                })?;
                Ok(Box::new(DirMoveCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            Dir::Delete { path } => {
                let path_c = path.clone();
                let handle =
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_prepare(&path_c))
                        .await
                        .with_context(|| format!("Failed to delete directory {}", path.display()))?
                        .with_context(|| {
                            format!("Failed to delete directory {}", path.display())
                        })?;
                Ok(Box::new(DirDeleteCommit {
                    handle,
                    path: path.clone(),
                }))
            }
        }
    }
}

#[derive(Debug)]
enum DirInverseCommit {
    Copy {
        to: PathBuf,
        backup: Option<atomic_fs::DeleteDirHandle>,
    },
    Move {
        from: PathBuf,
        to: PathBuf,
        backup: Option<atomic_fs::DeleteDirHandle>,
    },
    Delete {
        backup: Option<atomic_fs::DeleteDirHandle>,
    },
}

#[async_trait]
impl TaskInverseCommit for DirInverseCommit {
    async fn commit_inverse(self: Box<Self>) -> Result<()> {
        match *self {
            DirInverseCommit::Copy { to, backup } => {
                if to.exists() {
                    tokio::task::spawn_blocking({
                        let to = to.clone();
                        move || {
                            if to.is_dir() {
                                std::fs::remove_dir_all(&to)
                            } else {
                                std::fs::remove_file(&to)
                            }
                        }
                    })
                    .await
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .with_context(|| format!("Failed to delete directory {}", path.display()))?
                        .with_context(|| {
                            format!("Failed to delete directory {}", path.display())
                        })?;
                }
            }
            DirInverseCommit::Move { from, to, backup } => {
                if to.exists() {
                    tokio::task::spawn_blocking({
                        let from = from.clone();
                        let to = to.clone();
                        move || std::fs::rename(to, from)
                    })
                    .await
                    .with_context(|| {
                        format!(
                            "Failed to move directory from {} to {}",
                            to.display(),
                            from.display()
                        )
                    })?
                    .with_context(|| {
                        format!(
                            "Failed to move directory from {} to {}",
                            to.display(),
                            from.display()
                        )
                    })?;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .with_context(|| format!("Failed to delete directory {}", path.display()))?
                        .with_context(|| {
                            format!("Failed to delete directory {}", path.display())
                        })?;
                }
            }
            DirInverseCommit::Delete { backup } => {
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .with_context(|| format!("Failed to delete directory {}", path.display()))?
                        .with_context(|| {
                            format!("Failed to delete directory {}", path.display())
                        })?;
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for Dir {
    async fn prepare_inverse(&self) -> Result<Box<dyn TaskInverseCommit>> {
        match self {
            Dir::Copy { to, .. } | Dir::CopyFile { to, .. } => {
                let backup = atomic_fs::delete_dir_prepare(to)
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(Box::new(DirInverseCommit::Copy {
                    to: to.clone(),
                    backup,
                }))
            }
            Dir::Move { from, to } => {
                let backup = atomic_fs::delete_dir_prepare(to)
                    .with_context(|| format!("Failed to delete directory {}", to.display()))?;
                Ok(Box::new(DirInverseCommit::Move {
                    from: from.clone(),
                    to: to.clone(),
                    backup,
                }))
            }
            Dir::Delete { path } => {
                let backup = atomic_fs::delete_dir_prepare(path)
                    .with_context(|| format!("Failed to delete directory {}", path.display()))?;
                Ok(Box::new(DirInverseCommit::Delete { backup }))
            }
        }
    }
}
