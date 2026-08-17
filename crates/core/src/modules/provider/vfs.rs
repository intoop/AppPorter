use crate::{prelude::*, resource::windows::fs::RelPath};

pub(crate) trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

pub(crate) trait Vfs: Send + Sync {
    fn list(&self) -> Result<Vec<Entry>>;
    fn open(&self, path: &RelPath) -> Result<Box<dyn std::io::Read>>;
    fn open_seek(&self, path: &RelPath) -> Result<Box<dyn ReadSeek>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    kind: Kind,
    path: RelPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    File,
    Dir,
    Symlink { target: String },
}
