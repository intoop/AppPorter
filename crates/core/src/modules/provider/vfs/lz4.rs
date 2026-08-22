use super::{Entry, EntryKind, Kind, Source};
use crate::{prelude::*, resource::windows::fs::RelPath};
use lz4_flex::frame::FrameDecoder;
use std::io::{Cursor, Read as _, Seek as _};

pub(crate) struct Lz4 {
    name: String,
    source: Source,
}

impl Lz4 {
    pub(crate) fn new(name: String, source: Source) -> Self {
        Self { name, source }
    }
}

impl Kind for Lz4 {
    fn list(&mut self) -> Result<Vec<Entry>> {
        Ok(vec![Entry {
            kind: EntryKind::File,
            path: RelPath::new([self.name.clone()])?,
            size: None,
        }])
    }

    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>> {
        if path.segments() != std::slice::from_ref(&self.name) {
            return Error::ResourceContentPathUnavailable.log();
        }
        self.source.rewind()?;
        Ok(Box::new(FrameDecoder::new(&mut self.source)))
    }

    fn open_seek(&mut self, path: &RelPath) -> Result<Source> {
        let mut buffer = Vec::new();
        self.open(path)?.read_to_end(&mut buffer)?;
        Ok(Box::new(Cursor::new(buffer)))
    }
}
