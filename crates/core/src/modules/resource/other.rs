use crate::{prelude::*, resource::impl_enum};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum Resource {}
impl_enum!(Resource {});
