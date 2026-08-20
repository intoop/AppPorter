use super::{Entry, Kind, ReadSeek, Source, Vfs};
use crate::{prelude::*, resource::windows::fs::RelPath};
use ruzstd::decoding::StreamingDecoder;
use std::io::{Cursor, Read as _, Seek as _};

pub(crate) struct Zst {
    name: String,
    source: Source,
}

impl Zst {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        Ok(Self {
            name: path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .code(Error::FileNameUnavailable)?
                .to_owned(),
            source: Box::new(std::fs::File::open(path)?),
        })
    }
}

impl Vfs for Zst {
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
        Ok(Box::new(
            StreamingDecoder::new(&mut self.source).code(Error::Unknown)?,
        ))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
