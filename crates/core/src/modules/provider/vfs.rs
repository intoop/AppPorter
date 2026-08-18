pub(crate) mod bz2;
pub(crate) mod gz;
pub(crate) mod lz4;
pub(crate) mod sevenz;
pub(crate) mod tar;
pub(crate) mod xz;
pub(crate) mod zip;
pub(crate) mod zst;

use crate::{prelude::*, resource::windows::fs::RelPath};

pub(crate) trait ReadSeek: std::io::Read + std::io::Seek {}
impl<T: std::io::Read + std::io::Seek> ReadSeek for T {}

pub(crate) type Source = Box<dyn ReadSeek + Send + Sync>;

pub(crate) trait Vfs: Send + Sync {
    fn list(&mut self) -> Result<Vec<Entry>>;
    fn open(&mut self, path: &RelPath) -> Result<Box<dyn std::io::Read + '_>>;
    fn open_seek(&mut self, path: &RelPath) -> Result<Box<dyn ReadSeek>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    kind: Kind,
    path: RelPath,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    File,
    Dir,
    Symlink { target: String },
}

pub(crate) fn open_archive(path: &Path) -> Result<Box<dyn Vfs>> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let ends = |suffixes: &[&str]| suffixes.iter().any(|suffix| name.ends_with(suffix));

    let mut compressed: Option<Box<dyn Vfs>> = if ends(&[".tar.gz", ".tgz"]) {
        Some(Box::new(gz::Gz::new(path)?))
    } else if ends(&[".tar.bz2", ".tbz", ".tbz2"]) {
        Some(Box::new(bz2::Bz2::new(path)?))
    } else if ends(&[".tar.xz", ".txz"]) {
        Some(Box::new(xz::Xz::new(path)?))
    } else if ends(&[".tar.zst", ".tzst"]) {
        Some(Box::new(zst::Zst::new(path)?))
    } else if ends(&[".tar.lz4", ".tlz4"]) {
        Some(Box::new(lz4::Lz4::new(path)?))
    } else {
        None
    };
    if let Some(inner) = &mut compressed {
        let entry = inner
            .list()?
            .pop()
            .ok_code(Error::ResourceContentPathUnavailable)?;
        return Ok(Box::new(tar::Tar::from_reader(inner.open(&entry.path)?)?));
    }

    let format = [
        ("zip", ".zip"),
        ("7z", ".7z"),
        ("tar", ".tar"),
        ("gz", ".gz"),
        ("bz2", ".bz2"),
        ("xz", ".xz"),
        ("zst", ".zst"),
        ("lz4", ".lz4"),
    ]
    .into_iter()
    .find_map(|(format, suffix)| name.ends_with(suffix).then(|| format.to_owned()))
    .or_else(|| {
        infer::get_from_path(path)
            .ok()
            .flatten()
            .map(|kind| kind.extension().to_owned())
    })
    .ok_code(Error::ResourceContentPathUnavailable)?;

    Ok(match format.as_str() {
        "zip" => Box::new(zip::Zip::new(path)?),
        "7z" => Box::new(sevenz::SevenZ::new(path)?),
        "tar" => Box::new(tar::Tar::new(path)?),
        "gz" => Box::new(gz::Gz::new(path)?),
        "bz2" => Box::new(bz2::Bz2::new(path)?),
        "xz" => Box::new(xz::Xz::new(path)?),
        "zst" => Box::new(zst::Zst::new(path)?),
        "lz4" => Box::new(lz4::Lz4::new(path)?),
        _ => return Error::ResourceContentPathUnavailable.log(),
    })
}
