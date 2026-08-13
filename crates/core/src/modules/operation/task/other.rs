use crate::{
    operation::task::{NoopHandle, NoopTask, impl_handle_list, impl_task_list},
    prelude::*,
};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename = "Task")]
#[serde(rename_all = "camelCase")]
pub(crate) enum Task {
    Noop(NoopTask),
}
impl_task_list!(Task { Noop });

#[derive(Debug)]
pub(crate) enum Handle {
    Noop(Box<NoopHandle>),
}

impl_handle_list!(Handle { Noop });
