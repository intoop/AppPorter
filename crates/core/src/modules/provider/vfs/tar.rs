use super::{Entry, EntryKind, Kind, Source};
use crate::{prelude::*, resource::windows::fs::RelPath};
use std::io::{Cursor, Read as _, Seek as _};
use tar::{Archive, EntryType};

pub(crate) struct Tar(Source);

impl Tar {
    pub(crate) fn new(source: Source) -> Self {
        Self(source)
    }
}

impl Kind for Tar {
    fn list(&mut self) -> Result<Vec<Entry>> {
        self.0.rewind()?;
        let mut archive = Archive::new(&mut self.0);
        archive
            .entries()?
            .map(|entry| {
                let entry = entry?;
                Ok(Entry {
                    size: match entry.header().entry_type() {
                        EntryType::Directory | EntryType::Symlink | EntryType::Link => None,
                        _ => entry.header().size().ok(),
                    },
                    kind: match entry.header().entry_type() {
                        EntryType::Directory => EntryKind::Dir,
                        EntryType::Symlink | EntryType::Link => EntryKind::Symlink {
                            target: entry
                                .link_name()?
                                .map(|target| target.to_string_lossy().into_owned())
                                .unwrap_or_default(),
                        },
                        _ => EntryKind::File,
                    },
                    path: RelPath::new(
                        entry
                            .path()?
                            .components()
                            .filter_map(|component| component.as_os_str().to_str())
                            .filter(|segment| !segment.is_empty() && *segment != ".")
                            .map(str::to_owned)
                            .collect::<Vec<_>>(),
                    )?,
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

    fn open_seek(&mut self, path: &RelPath) -> Result<Source> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }

    fn extract(&mut self, root: &RelPath, dest: &Path) -> Result<()> {
        self.0.rewind()?;
        let mut archive = Archive::new(&mut self.0);
        for entry in archive.entries()? {
            let mut entry = entry?;
            let segments = entry
                .path()?
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .filter(|segment| !segment.is_empty() && *segment != ".")
                .map(str::to_owned)
                .collect::<Vec<_>>();

            let Some(rel) = segments.strip_prefix(root.segments()) else {
                continue;
            };
            let Some((name, parents)) = rel.split_last() else {
                continue;
            };

            let parent_path = parents
                .iter()
                .fold(dest.to_owned(), |base, segment| base.join(segment));
            std::fs::create_dir_all(&parent_path)?;
            entry.unpack(parent_path.join(name))?;
        }
        Ok(())
    }
}
