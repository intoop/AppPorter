use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::fs::{ResPath, file::File},
    },
    task::{Task, windows::fs},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Dir {
    path: ResPath,
    tracked: Vec<File>,
}

#[async_trait]
impl Kind for Dir {
    async fn detect(self) -> Result<ExistingStates> {
        let path = self.path.resolve()?;
        let Ok(metadata) = tokio::fs::metadata(&path).await else {
            return Ok(ExistingStates::Missing);
        };
        if !metadata.is_dir() {
            return Ok(ExistingStates::Broken);
        }

        Ok(ExistingStates::Exact)
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let path = self.path.resolve()?;

        let create = Task::FsDirCreate(fs::dir::Create { path: path.clone() });
        let delete = Task::FsDirDelete(fs::dir::Delete { path });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(delete)),
                ExpectedStates::Exact => Ok(Some(create)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(delete)),
                _ => Ok(Some(create)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(create)),
            },
        }
    }
}
