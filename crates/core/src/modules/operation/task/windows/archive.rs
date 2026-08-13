use crate::{
    operation::{
        task::{
            Handle, HandleList, Task, TaskList,
            windows::dir,
        },
        transaction::progress::{self, TaskProgressWeight},
    },
    prelude::*,
};
use appporter_utils::windows::archive;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "ArchiveExtract")]
pub(crate) struct Extract {
    archive_path: PathBuf,
    destination_path: PathBuf,
    password: Option<String>,
}
#[async_trait]
impl Task for Extract {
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
        if self.destination_path.exists() {
            Ok(TaskList::Noop(crate::operation::task::NoopTask))
        } else {
            Ok(TaskList::DirDelete(dir::Delete {
                path: self.destination_path,
            }))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = archive::extract_all(
            &self.archive_path,
            &self.destination_path,
            &optional_watch::Sender::from(progress::PROGRESS.get_sender()?),
            self.password.as_deref(),
        )
        .await?;
        Ok(HandleList::ArchiveExtract(Box::from(ExtractHandle {
            handle,
        })))
    }
}

#[derive(Debug)]
pub(crate) struct ExtractHandle {
    handle: archive::ExtractHandle,
}
#[async_trait]
impl Handle for ExtractHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        self.handle.commit().await?;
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
