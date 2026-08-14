use crate::{
    input::{InputValue, Inputs},
    prelude::*,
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

pub(crate) trait Source: Sized + Send + Sync + Debug {
    fn identifier(&self) -> &str;
    fn manifest(&self) -> &Manifest;
    fn get(&self, input_value: InputValue) -> InputValue;
}
