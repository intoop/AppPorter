use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::fs::{RelPath, ResPath},
    },
    task::{Task, windows::fs},
};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct File {
    path: ResPath,
    tracked: Tracked,
    content: Option<Content>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Content {
    pub(crate) vfs_id: String,
    pub(crate) path: RelPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Tracked {
    Hash(String),
}

#[async_trait]
impl Kind for File {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };
        if !metadata.is_file() {
            return Ok(ExistingStates::Broken);
        }

        match self.tracked {
            Tracked::Hash(hash) => {
                let content = tokio::fs::read(&path).await?;
                if Sha256::digest(&content)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>()
                    == hash
                {
                    Ok(ExistingStates::Exact)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let path = self.path.resolve()?;

        let produce = Task::FsFileProduce(fs::file::Produce {
            content: self.content,
            path: path.clone(),
        });
        let delete = Task::FsFileDelete(fs::file::Delete { path });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                ExpectedStates::Exact => Ok(Some(produce)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(Some(produce)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(produce)),
            },
        }
    }
}
