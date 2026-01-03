mod archive;
mod dir;
mod path_shim;
mod registry;
mod shortcut;

use super::*;
use crate::{
    prelude::*,
    transaction::task::{
        archive::ArchiveTask, dir::DirTask, path_shim::PathShimTask, registry::RegistryTask,
        shortcut::ShortcutTask,
    },
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Task {
    Archive(ArchiveTask),
    Dir(DirTask),
    PathShim(PathShimTask),
    Registry(RegistryTask),
    Shortcut(ShortcutTask),
}

impl Transaction {
    pub(super) async fn execute_task(&mut self, index: usize) -> TransactionResult<()> {
        let task = self.tasks[index].clone();

        match task {
            Task::Archive(archive_task) => archive_task.execute().await,
            Task::Dir(dir_task) => dir_task.execute().await,
            Task::PathShim(path_shim_task) => path_shim_task.execute().await,
            Task::Registry(registry_task) => registry_task.execute(),
            Task::Shortcut(shortcut_task) => shortcut_task.execute().await,
        }
    }
}
