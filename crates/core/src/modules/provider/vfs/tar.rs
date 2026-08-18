use super::{Entry, Kind, ReadSeek, Source, Vfs};
use crate::{prelude::*, resource::windows::fs::RelPath};
use std::io::{Cursor, Read as _, Seek as _};
use tar::{Archive, EntryType};

pub(crate) struct Tar(Source);

impl Tar {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        Ok(Self(Box::new(std::fs::File::open(path)?)))
    }

    pub(crate) fn from_reader(mut reader: impl std::io::Read) -> Result<Self> {
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;
        Ok(Self(Box::new(Cursor::new(buffer))))
    }
}

impl Vfs for Tar {
    fn list(&mut self) -> Result<Vec<Entry>> {
        self.0.rewind()?;
        let mut archive = Archive::new(&mut self.0);
        archive
            .entries()?
            .map(|entry| {
                let entry = entry?;
                Ok(Entry {
                    kind: match entry.header().entry_type() {
                        EntryType::Directory => Kind::Dir,
                        EntryType::Symlink | EntryType::Link => Kind::Symlink {
                            target: entry
                                .link_name()?
                                .map(|target| target.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                        },
                        _ => Kind::File,
                    },
                    path: RelPath::new(
                        entry
                            .path()?
                            .components()
                            .filter_map(|component| component.as_os_str().to_str())
                            .filter(|segment| !segment.is_empty() && *segment != ".")
                            .map(str::to_owned)
                            .collect::<Vec<_>>(),
                    ),
                })
            })
            .collect()
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        self.0.rewind()?;
        let mut archive = Archive::new(&mut self.0);
        for entry in archive.entries()? {
            let mut entry = entry?;
            let matched = entry
                .path()?
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .filter(|segment| !segment.is_empty() && *segment != ".")
                .eq(path.segments().iter().map(String::as_str));
            if matched {
                let mut buffer = Vec::new();
                entry.read_to_end(&mut buffer)?;
                return Ok(Box::new(Cursor::new(buffer)));
            }
        }
        Error::ResourceContentPathUnavailable.log()
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
