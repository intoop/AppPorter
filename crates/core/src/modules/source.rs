use crate::{input::Input, prelude::*};
use std::{fmt::Debug, sync::LazyLock};

const REGISTRY: &[(&str, &dyn Source)] = &[];

pub(crate) static ALL: LazyLock<Vec<(Manifest, &'static dyn Source)>> = LazyLock::new(|| {
    REGISTRY
        .iter()
        .filter_map(|(manifest, source)| Some((serde_json::from_str(manifest).ok()?, *source)))
        .collect()
});

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub(crate) identifier: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) matches: String,
}

pub(crate) trait Source: Send + Sync + Debug {
    fn get(&self, input_value: Input) -> Input;
}
