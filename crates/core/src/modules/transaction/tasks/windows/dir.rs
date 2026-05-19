use utils::folder::{CopyHandle, DeleteHandle, MoveHandle, copy, delete, r#move};

use crate::{
    prelude::*,
    transaction::{
        progress::{self, TaskProgressWeight},
        tasks::{Handle, HandleList, Task, TaskList, impl_handle_category, impl_task_category},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Dir {
    #[serde(rename = "dir.copy")]
    CopyForward(DirCopyForward),
    #[serde(skip)]
    CopyInverse(DirCopyInverse),
    #[serde(rename = "dir.move")]
    MoveForward(DirMoveForward),
    #[serde(skip)]
    MoveInverse(DirMoveInverse),
    #[serde(rename = "dir.delete")]
    DeleteForward(DirDeleteForward),
    #[serde(skip)]
    DeleteInverse(DirDeleteInverse),
}
impl_task_category!(Dir {
    CopyForward,
    CopyInverse,
    MoveForward,
    MoveInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug)]
pub(crate) enum DirHandle {
    CopyForward(Box<CopyForwardHandle>),
    CopyInverse(Box<CopyInverseHandle>),
    MoveForward(Box<MoveForwardHandle>),
    MoveInverse(Box<MoveInverseHandle>),
    DeleteForward(Box<DeleteForwardHandle>),
    DeleteInverse(Box<DeleteInverseHandle>),
}
impl_handle_category!(DirHandle {
    CopyForward,
    CopyInverse,
    MoveForward,
    MoveInverse,
    DeleteForward,
    DeleteInverse
});

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirCopy")]
pub(crate) struct DirCopyForward {
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Task for DirCopyForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: dir_io_weight(&self.from),
            execute: if self.to.exists() {
                dir_io_weight(&self.to).max(0.15)
            } else {
                0.04
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Dir(Dir::CopyInverse(DirCopyInverse {
            to: self.to.clone(),
            to_existed_before: self.to.exists(),
        })))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = copy(&self.from, &self.to, &progress::PROGRESS.get_sender()?).await?;
        Ok(HandleList::Dir(DirHandle::CopyForward(Box::from(
            CopyForwardHandle {
                handle,
                from: self.from,
                to: self.to,
            },
        ))))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirCopyInverse {
    to: PathBuf,
    to_existed_before: bool,
}

#[async_trait]
impl Task for DirCopyInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.to_existed_before { 0.04 } else { 0.01 },
            execute: dir_io_weight(&self.to),
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.to_existed_before {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleList::Dir(DirHandle::CopyInverse(Box::from(
            CopyInverseHandle {
                to: self.to,
                backup,
            },
        ))))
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
                    .with_context(|| format!("Failed to delete directory {}", to_clone.display()))
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirMove")]
pub(crate) struct DirMoveForward {
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Task for DirMoveForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        let is_same_volume = same_volume(&self.from, &self.to);

        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: if is_same_volume {
                0.02
            } else {
                dir_io_weight(&self.from)
            },
            execute: if is_same_volume {
                0.03
            } else {
                dir_io_weight(&self.from).max(0.15)
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Dir(Dir::MoveInverse(DirMoveInverse {
            from: self.from,
            to: self.to.clone(),
            to_existed_before: self.to.exists(),
        })))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = r#move(&self.from, &self.to, &progress::PROGRESS.get_sender()?).await?;
        Ok(HandleList::Dir(DirHandle::MoveForward(Box::from(
            MoveForwardHandle {
                handle,
                from: self.from,
                to: self.to,
            },
        ))))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirMoveInverse {
    from: PathBuf,
    to: PathBuf,
    to_existed_before: bool,
}

#[async_trait]
impl Task for DirMoveInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.to_existed_before { 0.04 } else { 0.01 },
            execute: 0.06,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.to_existed_before {
            delete(&self.to)
                .with_context(|| format!("Failed to backup directory {}", self.to.display()))?
        } else {
            None
        };
        Ok(HandleList::Dir(DirHandle::MoveInverse(Box::from(
            MoveInverseHandle {
                from: self.from,
                to: self.to,
                backup,
            },
        ))))
    }
}

#[derive(Debug)]
pub(crate) struct MoveForwardHandle {
    handle: MoveHandle,
    from: PathBuf,
    to: PathBuf,
}

#[async_trait]
impl Handle for MoveForwardHandle {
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

#[derive(Debug)]
pub(crate) struct MoveInverseHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl Handle for MoveInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.to.exists() {
            tokio::task::spawn_blocking({
                let from_clone = self.from.clone();
                let to_clone = self.to.clone();
                move || {
                    std::fs::rename(to_clone.clone(), from_clone.clone()).with_context(|| {
                        format!(
                            "Failed to move directory from {} to {}",
                            to_clone.display(),
                            from_clone.display()
                        )
                    })
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirDelete")]
pub(crate) struct DirDeleteForward {
    path: PathBuf,
}

#[async_trait]
impl Task for DirDeleteForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.04,
            execute: dir_io_weight(&self.path),
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Dir(Dir::DeleteInverse(DirDeleteInverse {
            path: self.path.clone(),
            path_existed_before: self.path.exists(),
        })))
    }

    async fn prepare(self) -> Result<HandleList> {
        let path_c = self.path.clone();
        let handle = tokio::task::spawn_blocking(move || delete(&path_c)).await??;
        Ok(HandleList::Dir(DirHandle::DeleteForward(Box::from(
            DeleteForwardHandle {
                handle,
                path: self.path,
            },
        ))))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirDeleteInverse {
    path: PathBuf,
    path_existed_before: bool,
}

#[async_trait]
impl Task for DirDeleteInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.path_existed_before { 0.04 } else { 0.01 },
            execute: if self.path_existed_before { 0.06 } else { 0.01 },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.path_existed_before {
            delete(&self.path)
                .with_context(|| format!("Failed to backup directory {}", self.path.display()))?
        } else {
            None
        };
        Ok(HandleList::Dir(DirHandle::DeleteInverse(Box::from(
            DeleteInverseHandle { backup },
        ))))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteForwardHandle {
    handle: Option<DeleteHandle>,
    path: PathBuf,
}

#[async_trait]
impl Handle for DeleteForwardHandle {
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
pub(crate) struct DeleteInverseHandle {
    backup: Option<DeleteHandle>,
}

#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(handle) = self.backup {
            let path = handle.original_path.clone();
            tokio::task::spawn_blocking(move || {
                handle
                    .rollback()
                    .with_context(|| format!("Failed to rollback directory {}", path.display()))
            })
            .await??;
        }
        Ok(())
    }
}

fn dir_io_weight(path: &Path) -> f64 {
    fn io_weight_for_bytes(bytes: u64) -> f64 {
        const FULL_WEIGHT_BYTES: u32 = 256 * 1024 * 1024;

        let capped_bytes =
            u32::try_from(bytes.min(u64::from(FULL_WEIGHT_BYTES))).unwrap_or(FULL_WEIGHT_BYTES);

        (f64::from(capped_bytes) / f64::from(FULL_WEIGHT_BYTES)).clamp(0.08, 1.0)
    }

    const LIMIT_BYTES: u64 = 256 * 1024 * 1024;

    let mut total = 0_u64;
    let mut pending = vec![path.to_path_buf()];

    while let Some(current) = pending.pop() {
        if total >= LIMIT_BYTES {
            return 1.0;
        }

        let Ok(metadata) = std::fs::metadata(&current) else {
            continue;
        };

        if metadata.is_file() {
            total = total.saturating_add(metadata.len());
            continue;
        }

        if metadata.is_dir()
            && let Ok(entries) = std::fs::read_dir(&current)
        {
            for entry in entries.flatten() {
                pending.push(entry.path());
            }
        }
    }

    io_weight_for_bytes(total)
}

fn same_volume(src: &Path, dst: &Path) -> bool {
    let src_abs = std::fs::canonicalize(src).unwrap_or_else(|_| src.to_path_buf());
    let dst_parent = dst
        .parent()
        .and_then(|path| std::fs::canonicalize(path).ok())
        .unwrap_or_else(|| dst.to_path_buf());

    src_abs.ancestors().last() == dst_parent.ancestors().last()
}
