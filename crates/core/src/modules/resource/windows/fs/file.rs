use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::fs::{ResPath, part::Part},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct File {
    path: ResPath,
    tracked: Tracked,
}

// todo
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Tracked {
    Hash(String),
    Parts(Vec<Part>),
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
                if blake3::hash(&content).to_hex().as_str() == hash {
                    Ok(ExistingStates::Unchanged)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
            Tracked::Parts(_) => todo!(),
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        todo!()
    }
}
