use crate::{
    prelude::*,
    resource::{ExistingStates, ExpectedStates, Kind, windows::reg::ResPath},
    task::{Task, windows::reg},
};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Value {
    pub(crate) path: ResPath,
    pub(crate) r#type: Type,
    pub(crate) name: Option<String>,
    pub(crate) tracked: Tracked,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Type {
    Sz(String),
    ExpandSz(String),
    MultiSz(Vec<String>),
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Tracked {
    Hash(String),
}

#[async_trait]
impl Kind for Value {
    async fn detect(self) -> Result<ExistingStates> {
        let Some(key) = self.path.open() else {
            return Ok(ExistingStates::Missing);
        };
        let Ok(value) = key.get_value(self.name.unwrap_or_default()) else {
            return Ok(ExistingStates::Missing);
        };
        if value.ty()
            != match self.r#type {
                Type::Sz(_) => windows_registry::Type::String,
                Type::ExpandSz(_) => windows_registry::Type::ExpandString,
                Type::MultiSz(_) => windows_registry::Type::MultiString,
                Type::Dword(_) => windows_registry::Type::U32,
                Type::Qword(_) => windows_registry::Type::U64,
                Type::Binary(_) => windows_registry::Type::Bytes,
            }
        {
            return Ok(ExistingStates::Broken);
        }

        match self.tracked {
            Tracked::Hash(hash) => {
                if Sha256::digest(&value)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>()
                    == hash
                {
                    Ok(ExistingStates::Exact)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
        }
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
