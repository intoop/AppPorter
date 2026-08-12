pub(crate) mod env_var;
pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod registry;

use crate::{prelude::*, resource::impl_resource_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Resource")]
#[serde(rename_all = "camelCase")]
pub(crate) enum ResourceList {}

//impl_resource_enum!(ResourceList {});
