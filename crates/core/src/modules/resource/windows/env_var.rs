use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind},
};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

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
        let key = match self.scope {
            Scope::User => CURRENT_USER.open("Environment"),
            Scope::Machine => {
                LOCAL_MACHINE.open(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
            }
        };
        let Ok(key) = key else {
            return Ok(ExistingStates::Missing);
        };
        let Ok(current) = key.get_string(&self.name) else {
            return Ok(ExistingStates::Missing);
        };

        Ok(match self.mode {
            Mode::Scalar { value, .. } => {
                if current == value {
                    ExistingStates::Exact
                } else {
                    ExistingStates::Modified
                }
            }
            Mode::ListEntry {
                value,
                separator,
                position,
            } => {
                let entries = current.split(separator.unwrap_or(';')).collect::<Vec<_>>();

                let Some(index) = entries
                    .iter()
                    .position(|entry| entry.eq_ignore_ascii_case(&value))
                else {
                    return Ok(ExistingStates::Missing);
                };

                let placed = match position {
                    ListPosition::Append => index == entries.len() - 1,
                    ListPosition::Prepend => index == 0,
                    ListPosition::Before { anchor } => entries
                        .iter()
                        .position(|entry| entry.eq_ignore_ascii_case(&anchor))
                        .is_some_and(|anchor_index| index < anchor_index),
                    ListPosition::After { anchor } => entries
                        .iter()
                        .position(|entry| entry.eq_ignore_ascii_case(&anchor))
                        .is_some_and(|anchor_index| index > anchor_index),
                };

                if placed {
                    ExistingStates::Exact
                } else {
                    ExistingStates::Modified
                }
            }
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
