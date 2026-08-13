use crate::{
    prelude::*,
    task::{impl_handle_list, impl_task_list},
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {}
impl_task_list!(Task {});

#[derive(Debug)]
pub(crate) enum Handle {}
impl_handle_list!(Handle {});
