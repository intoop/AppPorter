pub(crate) mod portable_app;
pub(crate) mod utils {
    pub(crate) mod exe;
}

use crate::{
    input::{Input, matcher::Match},
    instance::Instance,
    prelude::*,
    resource::Resource,
};
use std::fmt::Debug;

pub(crate) const ALL: &[&dyn Porter] = &[&portable_app::PortableApp];

#[must_use]
pub fn get_matching_porters(input: &Input) -> Vec<Manifest> {
    ALL.iter()
        .map(|porter| porter.manifest())
        .filter(|manifest| manifest.matches.matches(input))
        .collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub(crate) identifier: String,
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) matches: Match,
}

macro_rules! manifest {
    ({$($body:tt)*}) => {
        appporter_utils::lit!(crate::porter::Manifest { $($body)* })
    };
}

pub(crate) use manifest;

#[async_trait]
pub(crate) trait Porter: Send + Sync + Debug {
    fn manifest(&self) -> Manifest;
    async fn declare(
        &self,
        input_value: Input,
        instance_id: &str,
    ) -> Result<(Instance, Vec<Resource>)>;
}
