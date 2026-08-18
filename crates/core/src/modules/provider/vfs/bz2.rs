use super::{Entry, Kind, ReadSeek, Source, Vfs};
use crate::{prelude::*, resource::windows::fs::RelPath};
use bzip2::read::BzDecoder;
use std::io::{Cursor, Read as _, Seek as _};

pub(crate) struct Bz2 {
    name: String,
    source: Source,
}

impl Bz2 {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        Ok(Self {
            name: path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_code(Error::FileNameUnavailable)?
                .to_owned(),
            source: Box::new(std::fs::File::open(path)?),
        })
    }
}

impl Vfs for Bz2 {
    fn list(&mut self) -> Result<Vec<Entry>> {
        Ok(vec![Entry {
            kind: Kind::File,
            path: RelPath::new([self.name.clone()]),
        }])
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        if path.segments() != std::slice::from_ref(&self.name) {
            return Error::ResourceContentPathUnavailable.log();
        }
        self.source.rewind()?;
        Ok(Box::new(BzDecoder::new(&mut self.source)))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
