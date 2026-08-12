use crate::{
    operation::task::TaskList,
    prelude::*,
    resource::{
        ExistingStates, ExpectedStates, Kind,
        windows::reg::{ResPath, part::Part},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Value {
    path: ResPath,
    r#type: Type,
    name: Option<String>,
    tracked: Tracked,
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

// todo
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Tracked {
    Hash(String),
    Parts(Vec<Part>),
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
                if blake3::hash(&value).to_hex().as_str() == hash {
                    Ok(ExistingStates::Unchanged)
                } else {
                    Ok(ExistingStates::Modified)
                }
            }
            Tracked::Parts(_) => todo!(),
        }
    }

    async fn to_expected(
        self,
        existing_states: ExistingStates,
        expected_states: ExpectedStates,
    ) -> Result<TaskList> {
        Ok(todo!())
    }
}
