pub(crate) mod key;
pub(crate) mod part;
pub(crate) mod value;

use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResPath {
    pub hive: Hive,
    pub rel: RelPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Hive {
    Hkcu,
    Hklm,
    Hkcr,
    Hku,
}
impl Hive {
    fn resolve(&self) -> &windows_registry::Key {
        match self {
            Self::Hkcu => windows_registry::CURRENT_USER,
            Self::Hklm => windows_registry::LOCAL_MACHINE,
            Self::Hkcr => windows_registry::CLASSES_ROOT,
            Self::Hku => windows_registry::USERS,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);
