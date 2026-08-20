use crate::{
    input::{Input, matcher::Match},
    prelude::*,
};
use std::fmt::Debug;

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
        appporter_utils::lit!(crate::source::Manifest { $($body)* })
    };
}

pub(crate) use manifest;

pub(crate) trait Source: Send + Sync + Debug {
    fn manifest(&self) -> &Manifest;
    fn get(&self, input_value: Input) -> Input;
}
