use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::fs::ResPath},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Link {
    r#type: LinkType,
    path: ResPath,
    target: ResPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LinkType {
    Symlink,
    Hardlink,
    Junction,
}

#[async_trait]
impl Kind for Link {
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
