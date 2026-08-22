pub(crate) mod bz2;
pub(crate) mod dir;
pub(crate) mod gz;
pub(crate) mod lz4;
pub(crate) mod raw;
pub(crate) mod sevenz;
pub(crate) mod tar;
pub(crate) mod xz;
pub(crate) mod zip;
pub(crate) mod zst;

use crate::{
    prelude::*,
    resource::windows::fs::{
        RelPath,
        dir::{Entry, EntryKind},
    },
};
use std::io::{Read as _, Seek as _};

pub(crate) trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

pub(crate) type Source = Box<dyn ReadSeek + Send + Sync>;

pub(crate) trait Kind: Send + Sync {
    fn list(&mut self) -> Result<Vec<Entry>>;
    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>>;
    fn open_seek(&mut self, path: &RelPath) -> Result<Source>;

    fn extract(&mut self, root: &RelPath, dest: &Path) -> Result<()> {
        for entry in self.list()? {
            let Some(rel) = entry.path.segments().strip_prefix(root.segments()) else {
                continue;
            };
            let Some((name, parents)) = rel.split_last() else {
                continue;
            };

            let parent_path = parents
                .iter()
                .fold(dest.to_owned(), |base, segment| base.join(segment));
            std::fs::create_dir_all(&parent_path)?;

            if matches!(entry.kind, EntryKind::Dir) {
                std::fs::create_dir_all(parent_path.join(name))?;
            } else {
                let mut source = self.open(&entry.path)?;
                let mut dest_file = std::fs::File::create(parent_path.join(name))?;
                std::io::copy(&mut source, &mut dest_file)?;
            }
        }
        Ok(())
    }
}

pub(crate) trait Enum: Send + Sync {
    fn list(&mut self) -> Result<Vec<Entry>>;
    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>>;
    fn open_seek(&mut self, path: &RelPath) -> Result<Source>;
    fn extract(&mut self, root: &RelPath, dest: &Path) -> Result<()>;
}

macro_rules! impl_enum {
    ($vfs_list:ident { $($variant:ident),+ $(,)? }) => {
        use crate::provider::vfs::Kind as _;

        impl crate::provider::vfs::Enum for $vfs_list {
            fn list(&mut self) -> crate::prelude::Result<Vec<crate::provider::vfs::Entry>> {
                match self {
                    $(Self::$variant(vfs) => vfs.list(),)+
                }
            }

            fn open(
                &mut self,
                path: &crate::resource::windows::fs::RelPath,
            ) -> crate::prelude::Result<Box<dyn std::io::Read + '_>> {
                match self {
                    $(Self::$variant(vfs) => vfs.open(path),)+
                }
            }

            fn open_seek(
                &mut self,
                path: &crate::resource::windows::fs::RelPath,
            ) -> crate::prelude::Result<crate::provider::vfs::Source> {
                match self {
                    $(Self::$variant(vfs) => vfs.open_seek(path),)+
                }
            }

            fn extract(
                &mut self,
                root: &crate::resource::windows::fs::RelPath,
                dest: &std::path::Path,
            ) -> crate::prelude::Result<()> {
                match self {
                    $(Self::$variant(vfs) => vfs.extract(root, dest),)+
                }
            }
        }
    };
}
use impl_enum;

pub(crate) enum Vfs {
    Zip(zip::Zip),
    SevenZ(Box<sevenz::SevenZ>),
    Tar(tar::Tar),
    Gz(gz::Gz),
    Bz2(bz2::Bz2),
    Xz(xz::Xz),
    Zst(zst::Zst),
    Lz4(lz4::Lz4),
    Raw(raw::Raw),
    Dir(dir::Dir),
}

impl_enum!(Vfs {
    Zip,
    SevenZ,
    Tar,
    Gz,
    Bz2,
    Xz,
    Zst,
    Lz4,
    Raw,
    Dir,
});

impl Vfs {
    pub(crate) fn from_path(path: &Path) -> Result<Self> {
        if path.is_dir() {
            return Ok(Self::Dir(dir::Dir::new(path)));
        }

        let mut name = path
            .file_name()
            .and_then(|name| name.to_str())
            .code(Error::FileNameUnavailable)?
            .to_owned();
        let mut source: Source = Box::new(std::fs::File::open(path)?);

        loop {
            let extension = Path::new(&name)
                .extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_lowercase);
            let format = match extension.as_deref() {
                Some("zip") => Some("zip"),
                Some("7z") => Some("7z"),
                Some("tar") => Some("tar"),
                Some("gz" | "tgz") => Some("gz"),
                Some("bz2" | "tbz2") => Some("bz2"),
                Some("xz" | "txz") => Some("xz"),
                Some("zst" | "tzst") => Some("zst"),
                Some("lz4") => Some("lz4"),
                _ => {
                    let mut head = Vec::new();
                    (&mut source).take(512).read_to_end(&mut head)?;
                    source.rewind()?;
                    infer::get(&head).map(|kind| kind.extension())
                }
            };

            let stem = Path::new(&name)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or(&name)
                .to_owned();

            let mut peeled = match format {
                Some("zip") => return Ok(Self::Zip(zip::Zip::new(source)?)),
                Some("7z") => return Ok(Self::SevenZ(Box::new(sevenz::SevenZ::new(source)?))),
                Some("tar") => return Ok(Self::Tar(tar::Tar::new(source))),
                Some("gz") => Self::Gz(gz::Gz::new(stem.clone(), source)),
                Some("bz2") => Self::Bz2(bz2::Bz2::new(stem.clone(), source)),
                Some("xz") => Self::Xz(xz::Xz::new(stem.clone(), source)),
                Some("zst") => Self::Zst(zst::Zst::new(stem.clone(), source)),
                Some("lz4") => Self::Lz4(lz4::Lz4::new(stem.clone(), source)),
                _ => return Ok(Self::Raw(raw::Raw::new(name, source))),
            };

            source = peeled.open_seek(&RelPath::new([stem.clone()])?)?;
            name = stem;
        }
    }
}
