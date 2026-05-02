pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{
    prelude::*,
    transaction::tasks::{Mode, impl_category_list},
};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum CategoryList<M: Mode> {
    Archive(archive::Archive<M>),
    Dir(dir::Dir<M>),
    File(file::File<M>),
    PathShim(path_shim::PathShim<M>),
    Registry(registry::Registry<M>),
    Shortcut(shortcut::Shortcut<M>),
}

impl_category_list! {
    CategoryList {
        Archive,
        Dir,
        File,
        PathShim,
        Registry,
        Shortcut,
    }
}
