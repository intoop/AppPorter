use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::reg::{ResPath, value::Value},
    },
    task::{Task, windows::reg},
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
                ExistingStates::Exact => {}
                ExistingStates::Broken | ExistingStates::Missing | ExistingStates::Modified => {
                    modified = true;
                }
            }
        }

        Ok(if modified {
            ExistingStates::Modified
        } else {
            ExistingStates::Exact
        })
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let (scope, path) = self.path.resolve();

        let create = Task::RegKeyCreate(reg::key::Create {
            scope,
            path: path.clone(),
            values: self
                .tracked
                .into_iter()
                .map(|value| (value.name.unwrap_or_default(), value.r#type))
                .collect(),
        });
        let delete = Task::RegKeyDelete(reg::key::Delete { scope, path });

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
