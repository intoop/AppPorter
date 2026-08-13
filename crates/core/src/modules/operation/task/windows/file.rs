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
use appporter_utils::file;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "FileCopy")]
pub(crate) struct Copy {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
}
#[async_trait]
impl Task for Copy {
    fn progress_weight(&self) -> TaskProgressWeight {
        TaskProgressWeight {
            get_rollback_task: 0.02,
            prepare: file_io_weight(&self.from),
            execute: 0.03,
        }
    }

    async fn get_rollback_task(self) -> Result<TaskList> {
        if self.to.exists() {
            let backup = dir::take_backup(&self.to)?;
            Ok(TaskList::FileCopy(Self {
                from: backup,
                to: self.to,
            }))
        } else {
            Ok(TaskList::DirDelete(dir::Delete { path: self.to }))
        }
    }

    async fn prepare(self) -> Result<HandleList> {
        let handle = file::copy(
            &self.from,
            &self.to,
            &optional_watch::Sender::from(progress::PROGRESS.get_sender()?),
        )
        .await?;
        Ok(HandleList::FileCopy(Box::from(CopyHandle { handle })))
    }
}

#[derive(Debug)]
pub(crate) struct CopyHandle {
    handle: file::CopyHandle,
}
#[async_trait]
impl Handle for CopyHandle {
    async fn commit(self: Box<Self>) -> Result<()> {
        tokio::task::spawn_blocking(move || self.handle.commit()).await??;
        Ok(())
    }
}

fn file_io_weight(path: &Path) -> f64 {
    fn io_weight_for_bytes(bytes: u64) -> f64 {
        const FULL_WEIGHT_BYTES: u32 = 256 * 1024 * 1024;

        let capped_bytes =
            u32::try_from(bytes.min(u64::from(FULL_WEIGHT_BYTES))).unwrap_or(FULL_WEIGHT_BYTES);

        (f64::from(capped_bytes) / f64::from(FULL_WEIGHT_BYTES)).clamp(0.05, 1.0)
    }

    std::fs::metadata(path).map_or(0.1, |metadata| io_weight_for_bytes(metadata.len()))
}
