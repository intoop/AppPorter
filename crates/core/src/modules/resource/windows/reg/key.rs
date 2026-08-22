use crate::{
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::reg::{ResPath, value::Type},
    },
    task::{Task, windows::reg},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Key {
    pub(crate) path: ResPath,
    pub(crate) entries: Vec<Entry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    pub(crate) name: Option<String>,
    pub(crate) r#type: Type,
}

#[async_trait]
impl Kind for Key {
    async fn detect(self) -> Result<ExistingStates> {
        let Some(key) = self.path.open() else {
            return Ok(ExistingStates::Missing);
        };

        for entry in self.entries {
            if reg::value::get(&key, &entry.name.unwrap_or_default()) != Some(entry.r#type) {
                return Ok(ExistingStates::Modified);
            }
        }

        Ok(ExistingStates::Exact)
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
                .entries
                .into_iter()
                .map(|entry| (entry.name.unwrap_or_default(), entry.r#type))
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
