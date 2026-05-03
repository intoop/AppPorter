pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{
    prelude::*,
    transaction::tasks::{impl_handle_list, impl_task_list},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum TaskList {
    Archive(archive::Archive),
    Dir(dir::Dir),
    File(file::File),
    PathShim(path_shim::PathShim),
    Registry(registry::Registry),
    Shortcut(shortcut::Shortcut),
}

impl_task_list! {
    TaskList {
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
    Archive(archive::ArchiveHandle),
    Dir(dir::DirHandle),
    File(file::FileHandle),
    PathShim(path_shim::PathShimHandle),
    Registry(registry::RegistryHandle),
    Shortcut(shortcut::ShortcutHandle),
}

impl_handle_list! {
    HandleList {
        Archive,
        Dir,
        File,
        PathShim,
        Registry,
        Shortcut,
    }
}
