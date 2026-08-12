use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::registry::{ResPath, value::Value},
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
        todo!()
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        Ok(todo!())
    }
}
