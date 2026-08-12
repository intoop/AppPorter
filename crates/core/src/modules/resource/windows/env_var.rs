use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnvVar {
    scope: Scope,
    name: String,
    mode: Mode,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Scope {
    User,
    Machine,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    Scalar {
        value: String,
        expand: bool,
    },
    ListEntry {
        value: String,
        separator: Option<char>,
        position: ListPosition,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ListPosition {
    Append,
    Prepend,
    Before { anchor: String },
    After { anchor: String },
}

#[async_trait]
impl Kind for EnvVar {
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
