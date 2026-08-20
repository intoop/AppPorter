use super::{Entry, Kind, ReadSeek, Source, Vfs};
use crate::{prelude::*, resource::windows::fs::RelPath};
use std::io::{Cursor, Read as _};
use zip::ZipArchive;

pub(crate) struct Zip(ZipArchive<Source>);

impl Zip {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        let source: Source = Box::new(std::fs::File::open(path)?);
        Ok(Self(ZipArchive::new(source).code(Error::Unknown)?))
    }

    pub(crate) fn from_reader(mut reader: impl std::io::Read) -> Result<Self> {
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;
        let source: Source = Box::new(Cursor::new(buffer));
        Ok(Self(ZipArchive::new(source).code(Error::Unknown)?))
    }
}

impl Vfs for Zip {
    fn list(&mut self) -> Result<Vec<Entry>> {
        (0..self.0.len())
            .map(|index| {
                let mut entry = self.0.by_index(index).code(Error::Unknown)?;
                let path = RelPath::new(
                    entry
                        .name()
                        .split('/')
                        .filter(|segment| !segment.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>(),
                );
                let kind = if entry.is_symlink() {
                    let mut target = String::new();
                    entry.read_to_string(&mut target)?;
                    Kind::Symlink { target }
                } else if entry.is_dir() {
                    Kind::Dir
                } else {
                    Kind::File
                };
                Ok(Entry { kind, path })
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

    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
