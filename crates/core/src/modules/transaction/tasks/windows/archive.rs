use utils::windows::archive;

use crate::{
    prelude::*,
    transaction::{
        progress::{self, TaskProgressWeight},
        tasks::{Handle, HandleList, Task, TaskList, impl_handle_category, impl_task_category},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Archive {
    #[serde(rename = "archive.extract")]
    ExtractForward(ExtractForward),
    #[serde(skip)]
    ExtractInverse(ExtractInverse),
}
impl_task_category!(Archive {
    ExtractForward,
    ExtractInverse
});

#[derive(Debug)]
pub(crate) enum ArchiveHandle {
    ExtractForward(Box<ExtractForwardHandle>),
    ExtractInverse(Box<ExtractInverseHandle>),
}
impl_handle_category!(ArchiveHandle {
    ExtractForward,
    ExtractInverse
});

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "Extract")]
pub(crate) struct ExtractForward {
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}

#[async_trait]
impl Task for ExtractForward {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: file_io_weight(&self.archive_path),
            execute: if self.destination_path.exists() {
                path_io_weight(&self.destination_path).max(0.15)
            } else {
                0.04
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        let destination_path = self.destination_path;
        let existed_before = destination_path.exists();
        Ok(TaskList::Archive(Archive::ExtractInverse(ExtractInverse {
            destination_path,
            existed_before,
        })))
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = archive::extract_all(
            &self.archive_path,
            &self.destination_path,
            &progress::PROGRESS.get_sender()?,
            self.password.as_deref(),
        )
        .await
        .with_context(|| format!("Failed to extract archive {}", self.archive_path.display()))?;
        Ok(HandleList::Archive(ArchiveHandle::ExtractForward(
            Box::from(ExtractForwardHandle { handle }),
        )))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtractInverse {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl Task for ExtractInverse {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.01,
            prepare: 0.01,
            execute: if self.existed_before {
                0.01
            } else {
                path_io_weight(&self.destination_path)
            },
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        Ok(TaskList::Noop(crate::transaction::tasks::NoopTask))
    }

    async fn prepare(self) -> Result<HandleList> {
        Ok(HandleList::Archive(ArchiveHandle::ExtractInverse(
            Box::from(ExtractInverseHandle {
                existed_before: self.existed_before,
                destination_path: self.destination_path,
            }),
        )))
    }
}

#[derive(Debug)]
pub(crate) struct ExtractForwardHandle {
    handle: archive::ExtractHandle,
}

#[async_trait]
impl Handle for ExtractForwardHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle
            .commit()
            .await
            .context("Failed to extract archive")?;
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct ExtractInverseHandle {
    destination_path: PathBuf,
    existed_before: bool,
}

#[async_trait]
impl Handle for ExtractInverseHandle {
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

fn io_weight_for_bytes(bytes: u64) -> f64 {
    const FULL_WEIGHT_BYTES: u32 = 256 * 1024 * 1024;

    let capped_bytes =
        u32::try_from(bytes.min(u64::from(FULL_WEIGHT_BYTES))).unwrap_or(FULL_WEIGHT_BYTES);

    (f64::from(capped_bytes) / f64::from(FULL_WEIGHT_BYTES)).clamp(0.08, 1.0)
}

fn file_io_weight(path: &Path) -> f64 {
    std::fs::metadata(path).map_or(0.5, |metadata| io_weight_for_bytes(metadata.len()).max(0.2))
}

fn path_io_weight(path: &Path) -> f64 {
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
