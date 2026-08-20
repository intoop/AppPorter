use super::{Entry, Kind, ReadSeek, Source, Vfs};
use crate::{prelude::*, resource::windows::fs::RelPath};
use sevenz_rust2::{ArchiveReader, Password};
use std::io::Cursor;

pub(crate) struct SevenZ(ArchiveReader<Source>);

impl SevenZ {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        let source: Source = Box::new(std::fs::File::open(path)?);
        Ok(Self(
            ArchiveReader::new(source, Password::empty()).code(Error::Unknown)?,
        ))
    }

    pub(crate) fn from_reader(mut reader: impl std::io::Read) -> Result<Self> {
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;
        let source: Source = Box::new(Cursor::new(buffer));
        Ok(Self(
            ArchiveReader::new(source, Password::empty()).code(Error::Unknown)?,
        ))
    }
}

impl Vfs for SevenZ {
    fn list(&mut self) -> Result<Vec<Entry>> {
        Ok(self
            .0
            .archive()
            .files
            .iter()
            .map(|file| Entry {
                kind: if file.is_directory {
                    Kind::Dir
                } else {
                    Kind::File
                },
                path: RelPath::new(
                    file.name
                        .split(['/', '\\'])
                        .filter(|segment| !segment.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>(),
                ),
            })
            .collect())
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        Ok(Box::new(Cursor::new(
            self.0
                .read_file(&path.segments().join("/"))
                .code(Error::Unknown)?,
        )))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>> {
        Ok(Box::new(Cursor::new(
            self.0
                .read_file(&path.segments().join("/"))
                .code(Error::Unknown)?,
        )))
    }
}
