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

impl ResPath {
    pub(crate) fn open(&self) -> Option<windows_registry::Key> {
        self.hive.resolve().open(self.rel.0.join(r"\")).ok()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Hive {
    Hkcu,
    Hklm,
}
impl Hive {
    fn resolve(&self) -> &windows_registry::Key {
        match self {
            Self::Hkcu => windows_registry::CURRENT_USER,
            Self::Hklm => windows_registry::LOCAL_MACHINE,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub(crate) struct RelPath(Vec<String>);
