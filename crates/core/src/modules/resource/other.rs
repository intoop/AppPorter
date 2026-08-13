use crate::{prelude::*, resource::impl_resource_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Resource {}

impl_resource_enum!(Resource {});
