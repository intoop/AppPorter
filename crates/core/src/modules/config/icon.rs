use crate::prelude::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use pelite::{FileMap, PeFile};

#[tracing::instrument]
pub(crate) async fn from_path(path: &str) -> Result<String> {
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
            let path = path.to_owned();
            tokio::task::spawn_blocking(move || -> Result<String> {
                let map = FileMap::open(&path)?;
                let pe = PeFile::from_bytes(&map)?;

                let raw_icon = pe
                    .resources()
                    .ok()
                    .and_then(|resources| resources.icons().flatten().next())
                    .and_then(|(_, group)| {
                        let mut buffer = Vec::new();
                        group.write(&mut buffer).ok()?;
                        Some(buffer)
                    })
                    .code(Error::IconExtractionFailed)?;

                Ok(format!(
                    "data:image/x-icon;base64,{}",
                    STANDARD.encode(&raw_icon)
                ))
            })
            .await
            .code(Error::Unknown)?
        }
        "ico" => {
            let icon_data = tokio::fs::read(&path).await?;
            Ok(format!(
                "data:image/x-icon;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        "png" => {
            let icon_data = tokio::fs::read(&path).await?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        _ => Error::UnsupportedIconFormat.log(),
    }
}
