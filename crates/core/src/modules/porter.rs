pub(crate) mod portable_app;
pub(crate) mod utils {
    pub(crate) mod exe;
}

use crate::{
    input::{InputValue, Inputs},
    instance::Instance,
    prelude::*,
    resource::Resource,
};
use std::fmt::Debug;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub(crate) name: String,
    pub(crate) icon: Option<String>,
    pub(crate) version: String,
    pub(crate) author: String,
    pub(crate) description: String,
    pub(crate) inputs: Inputs,
}

pub(crate) trait Porter: Sized + Send + Sync + Debug {
    fn identifier(&self) -> &str;
    fn manifest(&self) -> &Manifest;
    fn declare(&self, input_value: InputValue, instance_id: &str) -> (Instance, Resource);
}
