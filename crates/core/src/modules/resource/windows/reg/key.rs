use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::reg::{ResPath, value::Value},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Key {
    path: ResPath,
    tracked: Vec<Value>,
}

#[async_trait]
impl Kind for Key {
    async fn detect(self) -> Result<ExistingStates> {
        if self.path.open().is_none() {
            return Ok(ExistingStates::Missing);
        }

        let mut modified = false;
        for value in self.tracked {
            match value.detect().await? {
                ExistingStates::Unchanged => {}
                ExistingStates::Broken | ExistingStates::Missing | ExistingStates::Modified => {
                    modified = true;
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
        Ok(todo!())
    }
}
