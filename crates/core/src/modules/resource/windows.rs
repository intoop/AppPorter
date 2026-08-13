pub(crate) mod fs;
pub(crate) mod path_shim;
pub(crate) mod reg;

use crate::{prelude::*, resource::impl_enum};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Resource {
    FsDir(fs::dir::Dir),
    FsFile(fs::file::File),
    FsLink(fs::link::Link),
    PathShim(path_shim::PathShim),
    RegKey(reg::key::Key),
    RegValue(reg::value::Value),
}

impl_enum!(Resource {
    FsDir,
    FsFile,
    FsLink,
    PathShim,
    RegKey,
    RegValue,
});
