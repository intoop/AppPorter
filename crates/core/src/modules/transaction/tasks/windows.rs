pub(crate) mod archive;
pub(crate) mod dir;
pub(crate) mod file;
pub(crate) mod path_shim;
pub(crate) mod registry;
pub(crate) mod shortcut;

use crate::{prelude::*, transaction::tasks::impl_category_list};

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(untagged)]
#[specta(rename = "Task")]
pub(crate) enum CategoryList {
    Archive(archive::Archive),
    Dir(dir::Dir),
    File(file::File),
    PathShim(path_shim::PathShim),
    Registry(registry::Registry),
    Shortcut(shortcut::Shortcut),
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
