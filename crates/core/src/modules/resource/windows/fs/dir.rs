use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::fs::{ResPath, file::File},
    },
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

        let mut modified = false;
        for file in self.tracked {
            match file.detect().await? {
                ExistingStates::Unchanged => {}
                ExistingStates::Modified => modified = true,
                ExistingStates::Broken | ExistingStates::Missing => {
                    return Ok(ExistingStates::Broken);
                }
            }
        }

        Ok(if modified {
            ExistingStates::Modified
        } else {
            ExistingStates::Unchanged
        })
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        todo!()
    }
}
