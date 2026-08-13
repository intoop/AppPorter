use crate::{
    operation::{
        task::{Handle, HandleList, Task, TaskList},
        transaction::progress::{self, TaskProgressWeight},
    },
    prelude::*,
};
use appporter_utils::dir;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirCopy")]
pub(crate) struct Copy {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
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
        if self.to.exists() {
            let backup = take_backup(&self.to)?;
            Ok(TaskList::DirMove(Move {
                from: backup,
                to: self.to,
            }))
        } else {
            Ok(TaskList::DirDelete(Delete { path: self.to }))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = dir::copy(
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
    handle: dir::CopyHandle,
}
#[async_trait]
impl Handle for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || self.handle.commit()).await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirMove")]
pub(crate) struct Move {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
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
        Ok(TaskList::DirMove(Self {
            from: self.to,
            to: self.from,
        }))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = dir::r#move(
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
    handle: dir::MoveHandle,
}
#[async_trait]
impl Handle for MoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || self.handle.commit()).await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "DirDelete")]
pub(crate) struct Delete {
    pub(crate) path: PathBuf,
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
        if self.path.exists() {
            let backup = take_backup(&self.path)?;
            Ok(TaskList::DirMove(Move {
                from: backup,
                to: self.path,
            }))
        } else {
            Ok(TaskList::Noop(crate::operation::task::NoopTask))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let path_c = self.path.clone();
        let handle = tokio::task::spawn_blocking(move || dir::delete(&path_c)).await??;
        Ok(HandleList::DirDelete(Box::from(DeleteHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    handle: Option<dir::DeleteHandle>,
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

pub(crate) fn take_backup(path: &Path) -> Result<PathBuf> {
    let file_name = path
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("backup"));
    let mut backup_name = std::ffi::OsString::from(".apporter_backup_");
    backup_name.push(Uuid::new_v4().to_string());
    backup_name.push("_");
    backup_name.push(file_name);
    let backup_path = path.with_file_name(&backup_name);
    std::fs::rename(path, &backup_path)?;
    Ok(backup_path)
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
