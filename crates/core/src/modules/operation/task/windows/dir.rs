use utils::folder;

use crate::{
    operation::{
        task::{Handle, HandleList, Task, TaskList},
        transaction::progress::{self, TaskProgressWeight},
    },
    prelude::*,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirCopy")]
pub(crate) struct Copy {
    from: PathBuf,
    to: PathBuf,
}
#[async_trait]
impl Task for Copy {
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
        Ok(TaskList::DirCopyInverse(CopyInverse {
            to: self.to.clone(),
            to_existed_before: self.to.exists(),
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = folder::copy(
            &self.from,
            &self.to,
            &optional_watch::Sender::from(progress::PROGRESS.get_sender()?),
        )
        .await?;
        Ok(HandleList::DirCopy(Box::from(CopyHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyHandle {
    handle: folder::CopyHandle,
}
#[async_trait]
impl Handle for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || self.handle.commit()).await??;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CopyInverse {
    to: PathBuf,
    to_existed_before: bool,
}
#[async_trait]
impl Task for CopyInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.to_existed_before { 0.04 } else { 0.01 },
            execute: dir_io_weight(&self.to),
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(
            crate::operation::task::NoopTask,
        ))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.to_existed_before {
            folder::delete(&self.to)?
        } else {
            None
        };
        Ok(HandleList::DirCopyInverse(Box::from(CopyInverseHandle {
            to: self.to,
            backup,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyInverseHandle {
    to: PathBuf,
    backup: Option<folder::DeleteHandle>,
}
#[async_trait]
impl Handle for CopyInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.to.exists() {
            tokio::task::spawn_blocking({
                let to_clone = self.to.clone();
                move || {
                    if to_clone.is_dir() {
                        std::fs::remove_dir_all(&to_clone)
                    } else {
                        std::fs::remove_file(&to_clone)
                    }
                }
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            tokio::task::spawn_blocking(move || handle.rollback()).await??;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirMove")]
pub(crate) struct Move {
    from: PathBuf,
    to: PathBuf,
}
#[async_trait]
impl Task for Move {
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
        Ok(TaskList::DirMoveInverse(MoveInverse {
            from: self.from,
            to: self.to.clone(),
            to_existed_before: self.to.exists(),
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = folder::r#move(
            &self.from,
            &self.to,
            &optional_watch::Sender::from(progress::PROGRESS.get_sender()?),
        )
        .await?;
        Ok(HandleList::DirMove(Box::from(MoveHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct MoveHandle {
    handle: folder::MoveHandle,
}
#[async_trait]
impl Handle for MoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || self.handle.commit()).await??;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct MoveInverse {
    from: PathBuf,
    to: PathBuf,
    to_existed_before: bool,
}
#[async_trait]
impl Task for MoveInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.to_existed_before { 0.04 } else { 0.01 },
            execute: 0.06,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(
            crate::operation::task::NoopTask,
        ))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.to_existed_before {
            folder::delete(&self.to)?
        } else {
            None
        };
        Ok(HandleList::DirMoveInverse(Box::from(MoveInverseHandle {
            from: self.from,
            to: self.to,
            backup,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct MoveInverseHandle {
    from: PathBuf,
    to: PathBuf,
    backup: Option<folder::DeleteHandle>,
}
#[async_trait]
impl Handle for MoveInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if self.to.exists() {
            tokio::task::spawn_blocking({
                let from_clone = self.from.clone();
                let to_clone = self.to.clone();
                move || std::fs::rename(to_clone, from_clone)
            })
            .await??;
        }
        if let Some(handle) = self.backup {
            tokio::task::spawn_blocking(move || handle.rollback()).await??;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirDelete")]
pub(crate) struct Delete {
    path: PathBuf,
}
#[async_trait]
impl Task for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.04,
            execute: dir_io_weight(&self.path),
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::DirDeleteInverse(DeleteInverse {
            path: self.path.clone(),
            path_existed_before: self.path.exists(),
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let path_c = self.path.clone();
        let handle = tokio::task::spawn_blocking(move || folder::delete(&path_c)).await??;
        Ok(HandleList::DirDelete(Box::from(DeleteHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: Option<folder::DeleteHandle>,
}
#[async_trait]
impl Handle for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(h) = self.handle {
            tokio::task::spawn_blocking(move || h.commit()).await??;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DeleteInverse {
    path: PathBuf,
    path_existed_before: bool,
}
#[async_trait]
impl Task for DeleteInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: if self.path_existed_before { 0.04 } else { 0.01 },
            execute: if self.path_existed_before { 0.06 } else { 0.01 },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(
            crate::operation::task::NoopTask,
        ))
    }

    async fn prepare(self) -> Result<HandleList> {
        let backup = if self.path_existed_before {
            folder::delete(&self.path)?
        } else {
            None
        };
        Ok(HandleList::DirDeleteInverse(Box::from(
            DeleteInverseHandle { backup },
        )))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteInverseHandle {
    backup: Option<folder::DeleteHandle>,
}
#[async_trait]
impl Handle for DeleteInverseHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(handle) = self.backup {
            tokio::task::spawn_blocking(move || handle.rollback()).await??;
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
