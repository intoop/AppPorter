use crate::{
    prelude::*,
    provider::vfs::{Enum as _, Vfs},
    resource::windows::fs::file::Content,
    task::{Handle, HandleKind, Kind, Task},
    transaction::progress::{self, TaskProgressWeight},
};

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FsDirCreate")]
pub(crate) struct Create {
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Create {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.02,
            execute: 0.02,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.path.exists() {
            Ok(None)
        } else {
            Ok(Some(Task::FsDirDelete(Delete { path: self.path })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        Ok(Handle::FsDirCreate(Box::from(CreateHandle {
            path: self.path,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CreateHandle {
    path: PathBuf,
}
#[async_trait]
impl HandleKind for CreateHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::fs::create_dir_all(&self.path).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FsDirProduce")]
pub(crate) struct Produce {
    pub(crate) content: Option<Content>,
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Produce {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 1.0,
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.path.exists() {
            let backup = take_backup(&self.path)?;
            Ok(Some(Task::FsDirMove(Move {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(Some(Task::FsDirDelete(Delete { path: self.path })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let parent_path = self.path.parent().code(Error::ParentDirectoryUnavailable)?;
        tokio::fs::create_dir_all(parent_path).await?;
        let temp_dir = tempfile::TempDir::new_in(parent_path)?;

        if let Some(content) = self.content {
            let target = temp_dir.path().to_owned();
            tokio::task::spawn_blocking(move || -> Result<()> {
                Vfs::from_path(&content.source_path)?.extract(&content.rel_path, &target)
            })
            .await??;
        }

        Ok(Handle::FsDirProduce(Box::from(ProduceHandle {
            temp_dir,
            dest: self.path,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct ProduceHandle {
    temp_dir: tempfile::TempDir,
    dest: PathBuf,
}
#[async_trait]
impl HandleKind for ProduceHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            if self.dest.exists() {
                let parent_path = self.dest.parent().code(Error::ParentDirectoryUnavailable)?;
                let file_name = self.dest.file_name().code(Error::FileNameUnavailable)?;
                let old_temp_dir = tempfile::Builder::new()
                    .prefix(".delete_")
                    .tempdir_in(parent_path)?;
                std::fs::rename(&self.dest, old_temp_dir.path().join(file_name))?;
            }
            std::fs::rename(self.temp_dir.path(), &self.dest)?;
            Ok(())
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FsDirCopy")]
pub(crate) struct Copy {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
}
#[async_trait]
impl Kind for Copy {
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

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.to.exists() {
            let backup = take_backup(&self.to)?;
            Ok(Some(Task::FsDirMove(Move {
                from: backup,
                to: self.to,
            })))
        } else {
            Ok(Some(Task::FsDirDelete(Delete { path: self.to })))
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let parent_path = self.to.parent().code(Error::ParentDirectoryUnavailable)?;
        tokio::fs::create_dir_all(parent_path).await?;
        let temp_dir = tempfile::TempDir::new_in(parent_path)?;
        let src_c = self.from.clone();
        let temp_path = temp_dir.path().to_path_buf();
        let tx = progress::PROGRESS.get_sender()?;
        tokio::task::spawn_blocking(move || {
            fs_extra::dir::copy_with_progress(
                &src_c,
                &temp_path,
                &fs_extra::dir::CopyOptions::new().content_only(true),
                |info| {
                    let pct = if info.total_bytes > 0 {
                        let ratio = u16::try_from(
                            (u128::from(info.copied_bytes.min(info.total_bytes)) * 1000)
                                / u128::from(info.total_bytes),
                        )
                        .unwrap_or(1000);
                        f64::from(ratio) / 10.0
                    } else {
                        100.0_f64
                    };
                    let _ = tx.send(pct);
                    fs_extra::dir::TransitProcessResult::ContinueOrAbort
                },
            )
        })
        .await??;

        Ok(Handle::FsDirCopy(Box::from(CopyHandle {
            temp_dir,
            dest: self.to,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyHandle {
    temp_dir: tempfile::TempDir,
    dest: PathBuf,
}
#[async_trait]
impl HandleKind for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            if self.dest.exists() {
                let parent_path = self.dest.parent().code(Error::ParentDirectoryUnavailable)?;
                let file_name = self.dest.file_name().code(Error::FileNameUnavailable)?;
                let old_temp_dir = tempfile::Builder::new()
                    .prefix(".delete_")
                    .tempdir_in(parent_path)?;
                std::fs::rename(&self.dest, old_temp_dir.path().join(file_name))?;
            }
            std::fs::rename(self.temp_dir.path(), &self.dest)?;
            Ok(())
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FsDirMove")]
pub(crate) struct Move {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
}
#[async_trait]
impl Kind for Move {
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

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        Ok(Some(Task::FsDirMove(Self {
            from: self.to,
            to: self.from,
        })))
    }

    async fn prepare(self) -> Result<Handle> {
        let Self { from, to } = self;

        let handle = if same_volume(&from, &to) {
            MoveHandle::Rename { src: from, dst: to }
        } else {
            let dst_parent_path = to.parent().code(Error::ParentDirectoryUnavailable)?;
            std::fs::create_dir_all(dst_parent_path)?;
            let temp_dir = tempfile::TempDir::new_in(dst_parent_path)?;
            let src_c = from.clone();
            let temp_path = temp_dir.path().to_path_buf();
            let tx = progress::PROGRESS.get_sender()?;
            tokio::task::spawn_blocking(move || {
                fs_extra::dir::copy_with_progress(
                    &src_c,
                    &temp_path,
                    &fs_extra::dir::CopyOptions::new().content_only(true),
                    |info| {
                        let pct = if info.total_bytes > 0 {
                            let ratio = u16::try_from(
                                (u128::from(info.copied_bytes.min(info.total_bytes)) * 1000)
                                    / u128::from(info.total_bytes),
                            )
                            .unwrap_or(1000);
                            f64::from(ratio) / 10.0
                        } else {
                            100.0_f64
                        };
                        let _ = tx.send(pct);
                        fs_extra::dir::TransitProcessResult::ContinueOrAbort
                    },
                )
            })
            .await??;

            MoveHandle::CopyRename {
                temp_dir,
                src: from,
                dst: to,
            }
        };

        Ok(Handle::FsDirMove(Box::from(handle)))
    }
}

#[derive(Debug)]
pub(crate) enum MoveHandle {
    Rename {
        src: PathBuf,
        dst: PathBuf,
    },
    CopyRename {
        temp_dir: tempfile::TempDir,
        src: PathBuf,
        dst: PathBuf,
    },
}
#[async_trait]
impl HandleKind for MoveHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || -> Result<()> {
            match *self {
                Self::Rename { src, dst } => {
                    std::fs::rename(src, dst)?;
                    Ok(())
                }
                Self::CopyRename { temp_dir, src, dst } => {
                    std::fs::rename(temp_dir.path(), dst)?;
                    if src.exists() {
                        let parent_path = src.parent().code(Error::ParentDirectoryUnavailable)?;
                        let file_name = src.file_name().code(Error::FileNameUnavailable)?;
                        let old_temp_dir = tempfile::Builder::new()
                            .prefix(".delete_")
                            .tempdir_in(parent_path)?;
                        std::fs::rename(&src, old_temp_dir.path().join(file_name))?;
                    }
                    Ok(())
                }
            }
        })
        .await??;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FsDirDelete")]
pub(crate) struct Delete {
    pub(crate) path: PathBuf,
}
#[async_trait]
impl Kind for Delete {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: 0.04,
            execute: dir_io_weight(&self.path),
        }
    }

    async fn get_rollback_task(self) -> Result<Option<Task>> {
        if self.path.exists() {
            let backup = take_backup(&self.path)?;
            Ok(Some(Task::FsDirMove(Move {
                from: backup,
                to: self.path,
            })))
        } else {
            Ok(None)
        }
    }

    async fn prepare(self) -> Result<Handle> {
        let handle = tokio::task::spawn_blocking(move || -> Result<DeleteHandle> {
            if !self.path.exists() {
                return Ok(DeleteHandle { temp_dir: None });
            }

            let parent_path = self.path.parent().code(Error::ParentDirectoryUnavailable)?;
            let file_name = self.path.file_name().code(Error::FileNameUnavailable)?;

            let temp_dir = tempfile::Builder::new()
                .prefix(".delete_")
                .tempdir_in(parent_path)?;

            std::fs::rename(&self.path, temp_dir.path().join(file_name))?;

            Ok(DeleteHandle {
                temp_dir: Some(temp_dir),
            })
        })
        .await??;
        Ok(Handle::FsDirDelete(Box::from(handle)))
    }
}

#[derive(Debug)]
pub(crate) struct DeleteHandle {
    temp_dir: Option<tempfile::TempDir>,
}
#[async_trait]
impl HandleKind for DeleteHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        if let Some(temp_dir) = self.temp_dir {
            tokio::task::spawn_blocking(move || std::fs::remove_dir_all(temp_dir.path())).await??;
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
