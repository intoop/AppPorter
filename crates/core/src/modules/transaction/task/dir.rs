use appporter_utils::atomic_fs;
use async_trait::async_trait;

use super::{
    TaskCommit, TaskExecute, TaskInverseCommit, TaskInverseExecute, TransactionError,
    TransactionResult,
};
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DirTask {
    Copy { from: PathBuf, to: PathBuf },
    Move { from: PathBuf, to: PathBuf },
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
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || atomic_fs::copy_dir_commit(self.handle))
            .await
            .map_err(|e| TransactionError::CopyDir {
                from: from.clone(),
                to: to.clone(),
                source: atomic_fs::AtomicFsError::Join(e),
            })?
            .map_err(|source| TransactionError::CopyDir { from, to, source })?;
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
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        let from = self.from.clone();
        let to = self.to.clone();
        tokio::task::spawn_blocking(move || atomic_fs::move_dir_commit(self.handle))
            .await
            .map_err(|e| TransactionError::MoveDir {
                from: from.clone(),
                to: to.clone(),
                source: atomic_fs::AtomicFsError::Join(e),
            })?
            .map_err(|source| TransactionError::MoveDir { from, to, source })?;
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
    async fn commit(self: Box<Self>) -> TransactionResult<()> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || atomic_fs::delete_dir_commit(self.handle))
            .await
            .map_err(|e| TransactionError::DeleteDir {
                path: path.clone(),
                source: atomic_fs::AtomicFsError::Join(e),
            })?
            .map_err(|source| TransactionError::DeleteDir { path, source })?;
        Ok(())
    }
}

#[async_trait]
impl TaskExecute for DirTask {
    async fn prepare(&self) -> TransactionResult<Box<dyn TaskCommit>> {
        match self {
            DirTask::Copy { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || {
                    atomic_fs::copy_dir_prepare(&from_c, &to_c)
                })
                .await
                .map_err(|e| TransactionError::CopyDir {
                    from: from.clone(),
                    to: to.clone(),
                    source: atomic_fs::AtomicFsError::Join(e),
                })?
                .map_err(|source| TransactionError::CopyDir {
                    from: from.clone(),
                    to: to.clone(),
                    source,
                })?;
                Ok(Box::new(DirCopyCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            DirTask::Move { from, to } => {
                let from_c = from.clone();
                let to_c = to.clone();
                let handle = tokio::task::spawn_blocking(move || {
                    atomic_fs::move_dir_prepare(&from_c, &to_c)
                })
                .await
                .map_err(|e| TransactionError::MoveDir {
                    from: from.clone(),
                    to: to.clone(),
                    source: atomic_fs::AtomicFsError::Join(e),
                })?
                .map_err(|source| TransactionError::MoveDir {
                    from: from.clone(),
                    to: to.clone(),
                    source,
                })?;
                Ok(Box::new(DirMoveCommit {
                    handle,
                    from: from.clone(),
                    to: to.clone(),
                }))
            }
            DirTask::Delete { path } => {
                let path_c = path.clone();
                let handle =
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_prepare(&path_c))
                        .await
                        .map_err(|e| TransactionError::DeleteDir {
                            path: path.clone(),
                            source: atomic_fs::AtomicFsError::Join(e),
                        })?
                        .map_err(|source| TransactionError::DeleteDir {
                            path: path.clone(),
                            source,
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
    async fn commit_inverse(self: Box<Self>) -> TransactionResult<()> {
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
                    .map_err(|e| TransactionError::DeleteDir {
                        path: to.clone(),
                        source: atomic_fs::AtomicFsError::Join(e),
                    })?
                    .map_err(|e| TransactionError::DeleteDir {
                        path: to.clone(),
                        source: atomic_fs::AtomicFsError::Io(e),
                    })?;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .map_err(|e| TransactionError::DeleteDir {
                            path: path.clone(),
                            source: atomic_fs::AtomicFsError::Join(e),
                        })?
                        .map_err(|source| TransactionError::DeleteDir { path, source })?;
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
                    .map_err(|e| TransactionError::MoveDir {
                        from: to.clone(),
                        to: from.clone(),
                        source: atomic_fs::AtomicFsError::Join(e),
                    })?
                    .map_err(|e| TransactionError::MoveDir {
                        from: to.clone(),
                        to: from.clone(),
                        source: atomic_fs::AtomicFsError::Io(e),
                    })?;
                }
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .map_err(|e| TransactionError::DeleteDir {
                            path: path.clone(),
                            source: atomic_fs::AtomicFsError::Join(e),
                        })?
                        .map_err(|source| TransactionError::DeleteDir { path, source })?;
                }
            }
            DirInverseCommit::Delete { backup } => {
                if let Some(handle) = backup {
                    let path = handle.original_path.clone();
                    tokio::task::spawn_blocking(move || atomic_fs::delete_dir_rollback(handle))
                        .await
                        .map_err(|e| TransactionError::DeleteDir {
                            path: path.clone(),
                            source: atomic_fs::AtomicFsError::Join(e),
                        })?
                        .map_err(|source| TransactionError::DeleteDir { path, source })?;
                }
            }
        }
        Ok(())
    }
}

#[async_trait]
impl TaskInverseExecute for DirTask {
    async fn prepare_inverse(&self) -> TransactionResult<Box<dyn TaskInverseCommit>> {
        match self {
            DirTask::Copy { to, .. } => {
                let backup = atomic_fs::delete_dir_prepare(to).map_err(|source| {
                    TransactionError::DeleteDir {
                        path: to.clone(),
                        source,
                    }
                })?;
                Ok(Box::new(DirInverseCommit::Copy {
                    to: to.clone(),
                    backup,
                }))
            }
            DirTask::Move { from, to } => {
                let backup = atomic_fs::delete_dir_prepare(to).map_err(|source| {
                    TransactionError::DeleteDir {
                        path: to.clone(),
                        source,
                    }
                })?;
                Ok(Box::new(DirInverseCommit::Move {
                    from: from.clone(),
                    to: to.clone(),
                    backup,
                }))
            }
            DirTask::Delete { path } => {
                let backup = atomic_fs::delete_dir_prepare(path).map_err(|source| {
                    TransactionError::DeleteDir {
                        path: path.clone(),
                        source,
                    }
                })?;
                Ok(Box::new(DirInverseCommit::Delete { backup }))
            }
        }
    }
}
