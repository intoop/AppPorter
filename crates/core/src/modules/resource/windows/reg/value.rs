use crate::{
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::reg::ResPath},
    task::{Task, windows::reg},
};
use std::mem::discriminant;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Value {
    pub(crate) path: ResPath,
    pub(crate) r#type: Type,
    pub(crate) name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Type {
    Sz(String),
    ExpandSz(String),
    MultiSz(Vec<String>),
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
}

#[async_trait]
impl Kind for Value {
    async fn detect(self) -> Result<ExistingStates> {
        let name = self.name.unwrap_or_default();
        let Some(existing) = self
            .path
            .open()
            .and_then(|key| reg::value::get(&key, &name))
        else {
            return Ok(ExistingStates::Missing);
        };

        Ok(if existing == self.r#type {
            ExistingStates::Exact
        } else if discriminant(&existing) == discriminant(&self.r#type) {
            ExistingStates::Modified
        } else {
            ExistingStates::Broken
        })
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<Option<Task>> {
        let (scope, path) = self.path.resolve();
        let name = self.name.unwrap_or_default();

        let set = Task::RegValueSet(reg::value::Set {
            scope,
            path: path.clone(),
            name: name.clone(),
            data: self.r#type,
        });
        let remove = Task::RegValueRemove(reg::value::Remove { scope, path, name });

        match existing_states {
            ExistingStates::Exact => match expected_states {
                ExpectedStates::Deleted => Ok(Some(remove)),
                _ => Ok(None),
            },
            ExistingStates::Modified => match expected_states {
                ExpectedStates::Deleted => Ok(Some(remove)),
                ExpectedStates::Exact => Ok(Some(set)),
                _ => Ok(None),
            },
            ExistingStates::Broken => match expected_states {
                ExpectedStates::Exist => Ok(None),
                ExpectedStates::Deleted => Ok(Some(remove)),
                _ => Ok(Some(set)),
            },
            ExistingStates::Missing => match expected_states {
                ExpectedStates::Deleted => Ok(None),
                _ => Ok(Some(set)),
            },
        }
    }
}
