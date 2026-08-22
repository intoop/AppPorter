use super::{Entry, EntryKind, Kind, Source};
use crate::{prelude::*, resource::windows::fs::RelPath};
use sevenz_rust2::{ArchiveReader, Password};
use std::io::Cursor;

pub(crate) struct SevenZ(ArchiveReader<Source>);

impl SevenZ {
    pub(crate) fn new(source: Source) -> Result<Self> {
        Ok(Self(
            ArchiveReader::new(source, Password::empty()).code(Error::Unknown)?,
        ))
    }
}

impl Kind for SevenZ {
    fn list(&mut self) -> Result<Vec<Entry>> {
        self.0
            .archive()
            .files
            .iter()
            .map(|file| {
                Ok(Entry {
                    kind: if file.is_directory {
                        EntryKind::Dir
                    } else {
                        EntryKind::File
                    },
                    size: (!file.is_directory).then_some(file.size),
                    path: RelPath::new(
                        file.name
                            .split(['/', '\\'])
                            .filter(|segment| !segment.is_empty())
                            .map(str::to_owned)
                            .collect::<Vec<_>>(),
                    )?,
                })
            })
            .collect()
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        Ok(Box::new(Cursor::new(
            self.0
                .read_file(&path.segments().join("/"))
                .code(Error::Unknown)?,
        )))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Source> {
        Ok(Box::new(Cursor::new(
            self.0
                .read_file(&path.segments().join("/"))
                .code(Error::Unknown)?,
        )))
    }
}
