use super::{Entry, EntryKind, Kind, Source};
use crate::{prelude::*, resource::windows::fs::RelPath};

pub(crate) struct Dir(PathBuf);

impl Dir {
    pub(crate) fn new(path: &Path) -> Self {
        Self(path.to_owned())
    }
}

impl Kind for Dir {
    fn list(&mut self) -> Result<Vec<Entry>> {
        let mut entries = Vec::new();
        let mut pending = vec![(self.0.clone(), Vec::new())];
        while let Some((dir, prefix)) = pending.pop() {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                let mut segments = prefix.clone();
                segments.push(name);

                let file_type = entry.file_type()?;
                let kind = if file_type.is_symlink() {
                    EntryKind::Symlink {
                        target: std::fs::read_link(entry.path())?
                            .to_string_lossy()
                            .into_owned(),
                    }
                } else if file_type.is_dir() {
                    pending.push((entry.path(), segments.clone()));
                    EntryKind::Dir
                } else {
                    EntryKind::File
                };

                entries.push(Entry {
                    size: file_type
                        .is_file()
                        .then(|| entry.metadata().ok().map(|metadata| metadata.len()))
                        .flatten(),
                    kind,
                    path: RelPath::new(segments)?,
                });
            }
        }
        Ok(entries)
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        Ok(Box::new(std::fs::File::open(
            path.segments()
                .iter()
                .fold(self.0.clone(), |base, segment| base.join(segment)),
        )?))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Source> {
        Ok(Box::new(std::fs::File::open(
            path.segments()
                .iter()
                .fold(self.0.clone(), |base, segment| base.join(segment)),
        )?))
    }
}
