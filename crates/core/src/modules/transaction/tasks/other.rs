use crate::{
    prelude::*,
    transaction::tasks::{NoopHandle, NoopTask, impl_handle_list, impl_task_list},
};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(untagged)]
#[serde(rename = "Task")]
#[serde(rename_all = "camelCase")]
pub(crate) enum TaskList {
    Noop(NoopTask),
}
impl_task_list! {
    TaskList {
        Noop,
    }
}

#[derive(Debug)]
pub(crate) enum HandleList {
    Noop(Box<NoopHandle>),
}

impl_handle_list! {
    HandleList {
        Noop,
    }
}
