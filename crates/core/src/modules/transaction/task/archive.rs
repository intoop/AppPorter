use appporter_utils::archive;

use super::*;
use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(super) enum ArchiveTask {
    Extract {
        archive_path: PathBuf,
        destination_path: PathBuf,
        password: Option<String>,
    },
}

impl ArchiveTask {
    pub(super) async fn execute(&self) -> TransactionResult<()> {
        match self {
            ArchiveTask::Extract {
                archive_path,
                destination_path,
                password,
            } => {
                archive::extract(
                    archive_path,
                    destination_path,
                    &progress::SENDER.get(),
                    password.as_deref(),
                )
                .await
                .map_err(|source| TransactionError::ExtractArchive {
                    path: archive_path.clone(),
                    source,
                })?;
                Ok(())
            }
        }
    }
}
