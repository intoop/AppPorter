pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{prelude::*, resource::impl_resource_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Resource")]
#[serde(rename_all = "camelCase")]
pub(crate) enum ResourceList {}

impl_resource_enum!(ResourceList {});
