pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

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
    Archive(archive::Archive),
    Dir(dir::Dir),
    File(file::File),
    PathShim(path_shim::PathShim),
    Registry(registry::Registry),
    Shortcut(shortcut::Shortcut),
}

impl_task_list! {
    TaskList {
        Noop,
        Archive,
        Dir,
        File,
        PathShim,
        Registry,
        Shortcut,
    }
}

#[derive(Debug)]
pub(crate) enum HandleList {
    Noop(Box<NoopHandle>),
    Archive(archive::ArchiveHandle),
    Dir(dir::DirHandle),
    File(file::FileHandle),
    PathShim(path_shim::PathShimHandle),
    Registry(registry::RegistryHandle),
    Shortcut(shortcut::ShortcutHandle),
}

impl_handle_list! {
    HandleList {
        Noop,
        Archive,
        Dir,
        File,
        PathShim,
        Registry,
        Shortcut,
    }
}
