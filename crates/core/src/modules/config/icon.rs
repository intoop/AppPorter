use crate::prelude::*;
use pelite::{FileMap, PeFile};
use serde_with::{base64::Base64, serde_as};

#[serde_as]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Icon {
    pub format: IconFormat,
    #[serde_as(as = "Base64")]
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub enum IconFormat {
    #[default]
    Ico,
    Png,
}

#[tracing::instrument]
pub fn from_path(path: &str) -> Result<Icon> {
    let path = Path::new(&path);

    if !path.exists() {
        return Error::FileNotFound.log();
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .code(Error::FileExtensionUnavailable)?;

    match extension.as_str() {
        "exe" => {
            let map = FileMap::open(path)?;
            let pe = PeFile::from_bytes(&map)?;

            let bytes = pe
                .resources()
                .ok()
                .and_then(|resources| resources.icons().flatten().next())
                .and_then(|(_, group)| {
                    let mut buffer = Vec::new();
                    group.write(&mut buffer).ok()?;
                    Some(buffer)
                })
                .code(Error::IconExtractionFailed)?;

            Ok(Icon {
                format: IconFormat::Ico,
                bytes,
            })
        }
        "ico" => Ok(Icon {
            format: IconFormat::Ico,
            bytes: std::fs::read(path)?,
        }),
        "png" => Ok(Icon {
            format: IconFormat::Png,
            bytes: std::fs::read(path)?,
        }),
        _ => Error::UnsupportedIconFormat.log(),
    }
}
