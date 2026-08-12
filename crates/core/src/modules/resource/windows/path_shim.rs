use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PathShim {
    scope: Scope,
    name: String,
    path: ResPath,
}

#[async_trait]
impl Kind for PathShim {
    async fn detect(self) -> Result<ExistingStates> {
        Ok(todo!())
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        Ok(todo!())
    }
}
