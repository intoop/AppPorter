use crate::{prelude::*, resource::impl_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Resource {}
impl_enum!(Resource {});
