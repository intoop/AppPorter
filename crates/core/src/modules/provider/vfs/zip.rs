use super::{Entry, EntryKind, Kind, Source};
use crate::{prelude::*, resource::windows::fs::RelPath};
use std::io::{Cursor, Read as _};
use zip::ZipArchive;

pub(crate) struct Zip(ZipArchive<Source>);

impl Zip {
    pub(crate) fn new(source: Source) -> Result<Self> {
        Ok(Self(ZipArchive::new(source).code(Error::Unknown)?))
    }
}

impl Kind for Zip {
    fn list(&mut self) -> Result<Vec<Entry>> {
        (0..self.0.len())
            .map(|index| {
                let mut entry = self.0.by_index(index).code(Error::Unknown)?;
                let size = entry.size();
                let path = RelPath::new(
                    entry
                        .name()
                        .code(Error::Unknown)?
                        .split('/')
                        .filter(|segment| !segment.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>(),
                )?;
                let kind = if entry.is_symlink() {
                    let mut target = String::new();
                    entry.read_to_string(&mut target)?;
                    EntryKind::Symlink { target }
                } else if entry.is_dir() {
                    EntryKind::Dir
                } else {
                    EntryKind::File
                };
                Ok(Entry {
                    size: matches!(kind, EntryKind::File).then_some(size),
                    kind,
                    path,
                })
            })
            .collect()
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        Ok(Box::new(
            self.0
                .by_name(&path.segments().join("/"))
                .code(Error::Unknown)?,
        ))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Source> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
