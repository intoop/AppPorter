use crate::{
    prelude::*,
    task::{impl_handle_enum, impl_enum},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {}
impl_enum!(Task {});

#[derive(Debug)]
pub(crate) enum Handle {}
impl_handle_enum!(Handle {});
